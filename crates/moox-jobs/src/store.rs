use laravel::db::{self, col, values};
use laravel::redis::{self, Commands};
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::mode::Mode;
use crate::recorder::RunRecord;

pub const WORKERS: &str = "moox_jobs_workers";
pub const RUNS: &str = "moox_jobs_runs";
const REDIS_WORKERS: &str = "moox:jobs:workers";
const REDIS_RUNS: &str = "moox:jobs:runs";
const ALIVE_FOR: i64 = 60;
const REDIS_RUN_LIMIT: isize = 1000;

#[derive(Clone, Debug, Deserialize, Serialize, laravel::db::FromRow)]
pub struct WorkerRecord {
    pub id: String,
    pub host: String,
    pub pid: i64,
    pub connection: String,
    pub queues: String,
    pub started_at: Timestamp,
    pub last_seen_at: Timestamp,
}

pub async fn write_runs(entries: &[RunRecord]) -> laravel::Result<()> {
    match Mode::current() {
        Mode::Redis => write_redis_runs(entries).await,
        _ => write_database_runs(entries).await,
    }
}

pub async fn write_worker(worker: &WorkerRecord) -> laravel::Result<()> {
    match Mode::current() {
        Mode::Redis => write_redis_worker(worker).await,
        _ => write_database_worker(worker).await,
    }
}

pub async fn workers() -> laravel::Result<Vec<WorkerRecord>> {
    match Mode::current() {
        Mode::Redis => redis_workers().await,
        _ => database_workers().await,
    }
}

pub async fn runs(limit: u64) -> laravel::Result<Vec<RunRecord>> {
    match Mode::current() {
        Mode::Redis => redis_runs(limit).await,
        _ => database_runs(limit).await,
    }
}

pub async fn prune() -> laravel::Result<(u64, u64)> {
    match Mode::current() {
        Mode::Redis => prune_redis().await,
        _ => prune_database().await,
    }
}

pub fn alive(last_seen_at: Timestamp) -> bool {
    laravel::now().timestamp().as_second() - last_seen_at.as_second() <= ALIVE_FOR
}

async fn write_database_runs(entries: &[RunRecord]) -> laravel::Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    let rows: Vec<_> = entries
        .iter()
        .map(|entry| {
            values! {
                job_id: entry.job_id.as_str(),
                name: entry.name.as_str(),
                connection: entry.connection.as_str(),
                queue: entry.queue.as_str(),
                attempt: entry.attempt,
                outcome: entry.outcome.as_str(),
                duration_ms: entry.duration_ms,
                finished_at: entry.finished_at,
            }
        })
        .collect();
    db::table(RUNS).insert(rows).await?;
    Ok(())
}

async fn write_database_worker(worker: &WorkerRecord) -> laravel::Result<()> {
    db::table(WORKERS)
        .upsert(
            values! {
                id: worker.id.as_str(),
                host: worker.host.as_str(),
                pid: worker.pid,
                connection: worker.connection.as_str(),
                queues: worker.queues.as_str(),
                started_at: worker.started_at,
                last_seen_at: worker.last_seen_at,
            },
            ["id"],
            ["connection", "queues", "last_seen_at"],
        )
        .await?;
    Ok(())
}

async fn database_workers() -> laravel::Result<Vec<WorkerRecord>> {
    let rows: Vec<WorkerRecord> = db::table(WORKERS)
        .order_by(col("last_seen_at").desc())
        .limit(50)
        .get()
        .await?;
    Ok(rows)
}

async fn database_runs(limit: u64) -> laravel::Result<Vec<RunRecord>> {
    let rows: Vec<RunRecord> = db::table(RUNS)
        .order_by(col("id").desc())
        .limit(limit)
        .get()
        .await?;
    Ok(rows)
}

async fn prune_database() -> laravel::Result<(u64, u64)> {
    let hours = i64::from(config::settings().keep_hours);
    let oldest = laravel::now().minus(hours.hours()).timestamp();
    let runs = db::table(RUNS)
        .filter(col("finished_at").lt(oldest))
        .delete()
        .await?;
    let workers = db::table(WORKERS)
        .filter(col("last_seen_at").lt(laravel::now().minus(1_i64.days()).timestamp()))
        .delete()
        .await?;
    Ok((runs, workers))
}

async fn write_redis_runs(entries: &[RunRecord]) -> laravel::Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    let mut redis = redis::default_connection()?;
    for entry in entries {
        let payload =
            serde_json::to_string(entry).map_err(|error| laravel::Error::msg(error.to_string()))?;
        redis.lpush(REDIS_RUNS, payload).await?;
    }
    redis.ltrim(REDIS_RUNS, 0, REDIS_RUN_LIMIT - 1).await?;
    Ok(())
}

async fn write_redis_worker(worker: &WorkerRecord) -> laravel::Result<()> {
    let payload =
        serde_json::to_string(worker).map_err(|error| laravel::Error::msg(error.to_string()))?;
    redis::hset(REDIS_WORKERS, &worker.id, payload).await?;
    Ok(())
}

async fn redis_workers() -> laravel::Result<Vec<WorkerRecord>> {
    let rows = redis::hgetall(REDIS_WORKERS).await?;
    let mut workers = Vec::new();
    for payload in rows.into_values() {
        if let Ok(worker) = serde_json::from_str::<WorkerRecord>(&payload) {
            workers.push(worker);
        }
    }
    workers.sort_by_key(|worker| std::cmp::Reverse(worker.last_seen_at));
    workers.truncate(50);
    Ok(workers)
}

async fn redis_runs(limit: u64) -> laravel::Result<Vec<RunRecord>> {
    let end = isize::try_from(limit.saturating_sub(1)).unwrap_or(0);
    let rows = redis::lrange(REDIS_RUNS, 0, end).await?;
    Ok(rows
        .into_iter()
        .filter_map(|payload| serde_json::from_str(&payload).ok())
        .collect())
}

async fn prune_redis() -> laravel::Result<(u64, u64)> {
    let hours = i64::from(config::settings().keep_hours);
    let oldest = laravel::now().minus(hours.hours()).timestamp().as_second();
    let runs = redis_runs(u64::try_from(REDIS_RUN_LIMIT).unwrap_or(1000)).await?;
    let kept: Vec<RunRecord> = runs
        .into_iter()
        .filter(|run| run.finished_at.as_second() >= oldest)
        .collect();
    let previous = redis::llen(REDIS_RUNS).await?;
    let removed_runs = previous.saturating_sub(kept.len());
    redis::del(REDIS_RUNS).await?;
    if !kept.is_empty() {
        write_redis_runs(&kept).await?;
    }
    let workers = redis_workers().await?;
    let stale_before = laravel::now().minus(1_i64.days()).timestamp().as_second();
    let mut removed_workers = 0_u64;
    for worker in workers {
        if worker.last_seen_at.as_second() < stale_before {
            redis::hdel(REDIS_WORKERS, &worker.id).await?;
            removed_workers += 1;
        }
    }
    Ok((u64::try_from(removed_runs).unwrap_or(0), removed_workers))
}
