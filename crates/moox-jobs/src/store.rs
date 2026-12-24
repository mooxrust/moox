use std::collections::{BTreeMap, BTreeSet};

use laravel::db::{self, col, values};
use laravel::redis::{self, Commands};
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::mode::Mode;
use crate::recorder::RunRecord;

pub const WORKERS: &str = "moox_jobs_workers";
pub const RUNS: &str = "moox_jobs_runs";
pub const MINUTES: &str = "moox_jobs_minutes";
pub const SNAPSHOTS: &str = "moox_jobs_snapshots";
pub const COUNTERS: &str = "moox_jobs_counters";
pub const HEALTH: &str = "moox_jobs_health";
pub const PROFILE: &str = "moox_jobs_profile";
const REDIS_WORKERS: &str = "moox:jobs:workers";
const ALIVE_FOR: i64 = 60;
const SHOW_FOR: i64 = 300;
pub const RUN_LIMIT: u64 = 1000;
const PAGE: u64 = 25;
const HISTORY_SECONDS: i64 = 7 * 24 * 60 * 60;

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

#[derive(Clone, Debug, Deserialize, Serialize, laravel::db::FromRow)]
pub struct MinuteRow {
    pub at: i64,
    pub connection: String,
    pub queue: String,
    pub payload: String,
}

#[derive(Clone, Debug)]
pub struct RunQuery {
    pub connection: String,
    pub queue: Option<String>,
    pub job_id: Option<String>,
    pub slow: bool,
    pub page: u64,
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
        Mode::Redis => redis_recent(limit).await,
        _ => database_recent(limit).await,
    }
}

pub async fn find_runs(query: &RunQuery) -> laravel::Result<(Vec<RunRecord>, bool)> {
    match Mode::current() {
        Mode::Redis => redis_find_runs(query).await,
        _ => database_find_runs(query).await,
    }
}

pub async fn merge_minutes<F>(rows: &[MinuteRow], merge: F) -> laravel::Result<()>
where
    F: Fn(Option<&str>, &str) -> laravel::Result<String>,
{
    if rows.is_empty() {
        return Ok(());
    }
    match Mode::current() {
        Mode::Redis => merge_redis_minutes(rows, merge).await,
        _ => merge_database_minutes(rows, merge).await,
    }
}

pub async fn write_counter(connection: &str, queue: &str, total: u64) -> laravel::Result<()> {
    match Mode::current() {
        Mode::Redis => {
            redis::hset(
                counters_key(connection),
                queue,
                i64::try_from(total).unwrap_or(i64::MAX),
            )
            .await?;
            Ok(())
        }
        _ => {
            db::table(COUNTERS)
                .upsert(
                    values! {
                        connection: connection,
                        queue: queue,
                        total: i64::try_from(total).unwrap_or(i64::MAX),
                    },
                    ["connection", "queue"],
                    ["total"],
                )
                .await?;
            Ok(())
        }
    }
}

pub async fn counters(connection: &str) -> laravel::Result<BTreeMap<String, u64>> {
    match Mode::current() {
        Mode::Redis => {
            let rows = redis::hgetall(&counters_key(connection)).await?;
            Ok(rows
                .into_iter()
                .filter_map(|(queue, total)| total.parse().ok().map(|total| (queue, total)))
                .collect())
        }
        _ => {
            let rows: Vec<(String, i64)> = db::table(COUNTERS)
                .filter(col("connection").eq(connection))
                .select(["queue", "total"])
                .get()
                .await?;
            Ok(rows
                .into_iter()
                .map(|(queue, total)| (queue, u64::try_from(total).unwrap_or(0)))
                .collect())
        }
    }
}

pub async fn save_health(connection: &str, payload: &str) -> laravel::Result<()> {
    match Mode::current() {
        Mode::Redis => {
            redis::set(&health_key(connection), payload).await?;
            Ok(())
        }
        _ => {
            db::table(HEALTH)
                .upsert(
                    values! {
                        connection: connection,
                        payload: payload,
                    },
                    ["connection"],
                    ["payload"],
                )
                .await?;
            Ok(())
        }
    }
}

pub async fn save_profile(connection: &str, verbosity: u8, density: u8) -> laravel::Result<()> {
    match Mode::current() {
        Mode::Redis => {
            redis::set(
                &profile_key(connection),
                encode(&ProfileRow { verbosity, density })?,
            )
            .await?;
            Ok(())
        }
        _ => {
            db::table(PROFILE)
                .upsert(
                    values! {
                        connection: connection,
                        verbosity: i16::from(verbosity),
                        density: i16::from(density),
                    },
                    ["connection"],
                    ["verbosity", "density"],
                )
                .await?;
            Ok(())
        }
    }
}

pub async fn load_profile(connection: &str) -> laravel::Result<Option<(u8, u8)>> {
    match Mode::current() {
        Mode::Redis => {
            let Some(payload) = redis::get(&profile_key(connection)).await? else {
                return Ok(None);
            };
            let row: ProfileRow = serde_json::from_str(&payload)
                .map_err(|error| laravel::Error::msg(error.to_string()))?;
            Ok(Some((row.verbosity, row.density)))
        }
        _ => {
            let row: Option<(i16, i16)> = db::table(PROFILE)
                .filter(col("connection").eq(connection))
                .select(["verbosity", "density"])
                .first()
                .await?;
            Ok(row.and_then(|(verbosity, density)| {
                Some((u8::try_from(verbosity).ok()?, u8::try_from(density).ok()?))
            }))
        }
    }
}

pub async fn load_health(connection: &str) -> laravel::Result<Option<String>> {
    match Mode::current() {
        Mode::Redis => redis::get(&health_key(connection)).await,
        _ => {
            let row: Option<(String,)> = db::table(HEALTH)
                .filter(col("connection").eq(connection))
                .select(["payload"])
                .first()
                .await?;
            Ok(row.map(|value| value.0))
        }
    }
}

pub async fn minutes(since: i64) -> laravel::Result<Vec<MinuteRow>> {
    match Mode::current() {
        Mode::Redis => redis_minutes(since).await,
        _ => database_minutes(since).await,
    }
}

pub async fn save_snapshot(connection: &str, payload: &str) -> laravel::Result<()> {
    match Mode::current() {
        Mode::Redis => {
            redis::set(&snapshot_key(connection), payload).await?;
            Ok(())
        }
        _ => {
            db::table(SNAPSHOTS)
                .upsert(
                    values! {
                        connection: connection,
                        payload: payload,
                    },
                    ["connection"],
                    ["payload"],
                )
                .await?;
            Ok(())
        }
    }
}

pub async fn load_snapshot(connection: &str) -> laravel::Result<Option<String>> {
    match Mode::current() {
        Mode::Redis => redis::get(&snapshot_key(connection)).await,
        _ => {
            let row: Option<(String,)> = db::table(SNAPSHOTS)
                .filter(col("connection").eq(connection))
                .select(["payload"])
                .first()
                .await?;
            Ok(row.map(|value| value.0))
        }
    }
}

pub async fn known_queues(connection: &str) -> laravel::Result<Vec<String>> {
    match Mode::current() {
        Mode::Redis => redis_queues(connection).await,
        _ => database_known_queues(connection).await,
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

fn snapshot_key(connection: &str) -> String {
    format!("moox:jobs:snapshot:{connection}")
}

fn minutes_key(connection: &str) -> String {
    format!("moox:jobs:minutes:{connection}")
}

fn minutes_lock_key(connection: &str) -> String {
    format!("moox:jobs:minutes-lock:{connection}")
}

fn counters_key(connection: &str) -> String {
    format!("moox:jobs:counters:{connection}")
}

fn health_key(connection: &str) -> String {
    format!("moox:jobs:health:{connection}")
}

fn profile_key(connection: &str) -> String {
    format!("moox:jobs:profile:{connection}")
}

#[derive(Deserialize, Serialize)]
struct ProfileRow {
    verbosity: u8,
    density: u8,
}

fn queues_key(connection: &str) -> String {
    format!("moox:jobs:queues:{connection}")
}

fn runs_key(connection: &str, queue: &str) -> String {
    format!("moox:jobs:runs:{connection}:{queue}")
}

fn minute_field(at: i64, queue: &str) -> String {
    format!("{at}:{queue}")
}

fn keep_seconds() -> i64 {
    i64::from(config::settings().keep_hours.min(24)) * 3600
}

fn encode(value: &impl Serialize) -> laravel::Result<String> {
    serde_json::to_string(value).map_err(|error| laravel::Error::msg(error.to_string()))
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
    trim_database_runs(entries).await
}

async fn trim_database_runs(entries: &[RunRecord]) -> laravel::Result<()> {
    let mut queues = BTreeSet::new();
    for entry in entries {
        queues.insert((entry.connection.clone(), entry.queue.clone()));
    }
    for (connection, queue) in queues {
        let extra: Vec<(i64,)> = db::table(RUNS)
            .filter(col("connection").eq(connection.as_str()))
            .filter(col("queue").eq(queue.as_str()))
            .order_by(col("finished_at").desc())
            .order_by(col("id").desc())
            .offset(RUN_LIMIT)
            .select(["id"])
            .get()
            .await?;
        if extra.is_empty() {
            continue;
        }
        let ids: Vec<i64> = extra.into_iter().map(|row| row.0).collect();
        db::table(RUNS)
            .filter(col("id").is_in(&ids))
            .delete()
            .await?;
    }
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
    let since = laravel::now().minus(SHOW_FOR.seconds()).timestamp();
    let rows: Vec<WorkerRecord> = db::table(WORKERS)
        .filter(col("last_seen_at").ge(since))
        .order_by(col("last_seen_at").desc())
        .limit(50)
        .get()
        .await?;
    Ok(rows)
}

async fn database_recent(limit: u64) -> laravel::Result<Vec<RunRecord>> {
    let rows: Vec<RunRecord> = db::table(RUNS)
        .order_by(col("finished_at").desc())
        .order_by(col("id").desc())
        .limit(limit)
        .get()
        .await?;
    Ok(rows)
}

async fn database_find_runs(query: &RunQuery) -> laravel::Result<(Vec<RunRecord>, bool)> {
    let mut builder = db::table(RUNS).filter(col("connection").eq(query.connection.as_str()));
    if let Some(queue) = &query.queue {
        builder = builder.filter(col("queue").eq(queue.as_str()));
    }
    if let Some(job_id) = &query.job_id {
        builder = builder.filter(col("job_id").eq(job_id.as_str()));
    }
    if query.slow {
        builder = builder.filter(col("duration_ms").ge(1000));
    }
    let page = query.page.max(1);
    let rows: Vec<RunRecord> = builder
        .order_by(col("finished_at").desc())
        .order_by(col("id").desc())
        .for_page(page, PAGE + 1)
        .get()
        .await?;
    let more = rows.len() as u64 > PAGE;
    Ok((rows.into_iter().take(PAGE as usize).collect(), more))
}

async fn merge_database_minutes<F>(rows: &[MinuteRow], merge: F) -> laravel::Result<()>
where
    F: Fn(Option<&str>, &str) -> laravel::Result<String>,
{
    db::transaction(async |tx| {
        for row in rows {
            let at = row.at;
            let connection = row.connection.as_str();
            let queue = row.queue.as_str();
            let empty = "{}";
            db::query!(
                tx,
                "INSERT INTO moox_jobs_minutes (at, connection, queue, payload)
                 VALUES ({at}, {connection}, {queue}, {empty})
                 ON CONFLICT (at, connection, queue) DO NOTHING"
            )
            .insert()
            .await?;
            let current: String = db::query!(
                tx,
                "SELECT payload FROM moox_jobs_minutes
                 WHERE at = {at} AND connection = {connection} AND queue = {queue}
                 FOR UPDATE"
            )
            .scalar()
            .await?
            .ok_or_else(|| laravel::Error::msg("minute row disappeared"))?;
            let payload = merge(Some(current.as_str()), &row.payload)?;
            db::query!(
                tx,
                "UPDATE moox_jobs_minutes SET payload = {payload}
                 WHERE at = {at} AND connection = {connection} AND queue = {queue}"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await
}

async fn database_known_queues(connection: &str) -> laravel::Result<Vec<String>> {
    let mut queues = BTreeSet::new();
    let minutes: Vec<(String,)> = db::table(MINUTES)
        .filter(col("connection").eq(connection))
        .select(["queue"])
        .get()
        .await
        .unwrap_or_default();
    queues.extend(minutes.into_iter().map(|row| row.0));
    let recorded: Vec<(String,)> = db::table(RUNS)
        .filter(col("connection").eq(connection))
        .select(["queue"])
        .get()
        .await
        .unwrap_or_default();
    queues.extend(recorded.into_iter().map(|row| row.0));
    Ok(queues.into_iter().collect())
}

async fn database_minutes(since: i64) -> laravel::Result<Vec<MinuteRow>> {
    let rows: Vec<MinuteRow> = db::table(MINUTES)
        .filter(col("at").ge(since))
        .order_by(col("at").asc())
        .get()
        .await?;
    Ok(rows)
}

async fn prune_database() -> laravel::Result<(u64, u64)> {
    let oldest = laravel::now().minus(keep_seconds().seconds()).timestamp();
    let runs = db::table(RUNS)
        .filter(col("finished_at").lt(oldest))
        .delete()
        .await?;
    let workers = db::table(WORKERS)
        .filter(col("last_seen_at").lt(laravel::now().minus(1_i64.days()).timestamp()))
        .delete()
        .await?;
    db::table(MINUTES)
        .filter(col("at").lt(laravel::now().timestamp().as_second() - HISTORY_SECONDS))
        .delete()
        .await?;
    Ok((runs, workers))
}

async fn write_redis_runs(entries: &[RunRecord]) -> laravel::Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    let mut grouped: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for entry in entries {
        grouped
            .entry((entry.connection.clone(), entry.queue.clone()))
            .or_default()
            .push(encode(entry)?);
    }
    let redis = redis::default_connection()?;
    let _: () = redis
        .pipeline(|pipe| {
            for ((connection, queue), payloads) in &grouped {
                pipe.sadd(queues_key(connection), queue).ignore();
                let key = runs_key(connection, queue);
                for payload in payloads.iter().rev() {
                    pipe.lpush(&key, payload).ignore();
                }
                pipe.ltrim(&key, 0, (RUN_LIMIT as isize) - 1).ignore();
            }
        })
        .await?;
    Ok(())
}

async fn write_redis_worker(worker: &WorkerRecord) -> laravel::Result<()> {
    redis::hset(REDIS_WORKERS, &worker.id, encode(worker)?).await?;
    Ok(())
}

async fn redis_worker_records() -> laravel::Result<Vec<WorkerRecord>> {
    let rows = redis::hgetall(REDIS_WORKERS).await?;
    let mut workers = Vec::new();
    for payload in rows.into_values() {
        if let Ok(worker) = serde_json::from_str::<WorkerRecord>(&payload) {
            workers.push(worker);
        }
    }
    Ok(workers)
}

async fn redis_workers() -> laravel::Result<Vec<WorkerRecord>> {
    let mut workers = redis_worker_records().await?;
    let since = laravel::now().timestamp().as_second() - SHOW_FOR;
    workers.retain(|worker| worker.last_seen_at.as_second() >= since);
    workers.sort_by_key(|worker| std::cmp::Reverse(worker.last_seen_at));
    workers.truncate(50);
    Ok(workers)
}

async fn redis_queues(connection: &str) -> laravel::Result<Vec<String>> {
    let mut queues: Vec<String> = redis::smembers(&queues_key(connection))
        .await?
        .into_iter()
        .collect();
    queues.sort();
    Ok(queues)
}

async fn redis_recent(limit: u64) -> laravel::Result<Vec<RunRecord>> {
    let connection = laravel::queue::manager().default_connection().to_owned();
    let mut runs = Vec::new();
    for queue in redis_queues(&connection).await? {
        runs.extend(redis_queue_runs(&connection, &queue, RUN_LIMIT).await?);
    }
    runs.sort_by_key(|run| std::cmp::Reverse(run.finished_at));
    runs.truncate(limit as usize);
    Ok(runs)
}

async fn redis_queue_runs(
    connection: &str,
    queue: &str,
    limit: u64,
) -> laravel::Result<Vec<RunRecord>> {
    let end = isize::try_from(limit.saturating_sub(1)).unwrap_or(0);
    let rows = redis::lrange(&runs_key(connection, queue), 0, end).await?;
    Ok(rows
        .into_iter()
        .filter_map(|payload| serde_json::from_str(&payload).ok())
        .collect())
}

async fn redis_find_runs(query: &RunQuery) -> laravel::Result<(Vec<RunRecord>, bool)> {
    let queues = match &query.queue {
        Some(queue) => vec![queue.clone()],
        None => redis_queues(&query.connection).await?,
    };
    let mut runs = Vec::new();
    for queue in queues {
        runs.extend(redis_queue_runs(&query.connection, &queue, RUN_LIMIT).await?);
    }
    runs.retain(|run| {
        query
            .job_id
            .as_ref()
            .is_none_or(|job_id| run.job_id == *job_id)
            && (!query.slow || run.duration_ms >= 1000)
    });
    runs.sort_by_key(|run| std::cmp::Reverse(run.finished_at));
    let page = query.page.max(1);
    let start = ((page - 1) * PAGE) as usize;
    let more = runs.len() > start + PAGE as usize;
    Ok((
        runs.into_iter().skip(start).take(PAGE as usize).collect(),
        more,
    ))
}

async fn merge_redis_minutes<F>(rows: &[MinuteRow], merge: F) -> laravel::Result<()>
where
    F: Fn(Option<&str>, &str) -> laravel::Result<String>,
{
    let connection = rows[0].connection.as_str();
    let lock = minutes_lock_key(connection);
    for _ in 0..50 {
        if redis::set_nx(&lock, "1").await? {
            redis::expire(&lock, 5_i64.seconds()).await?;
            let result = merge_redis_minutes_locked(rows, &merge).await;
            let _ = redis::del(&lock).await;
            return result;
        }
        laravel::task::sleep(20_i64.milliseconds()).await;
    }
    Err(laravel::Error::msg("minute store is busy"))
}

async fn merge_redis_minutes_locked<F>(rows: &[MinuteRow], merge: &F) -> laravel::Result<()>
where
    F: Fn(Option<&str>, &str) -> laravel::Result<String>,
{
    for row in rows {
        let current = redis::hget(
            &minutes_key(&row.connection),
            minute_field(row.at, &row.queue),
        )
        .await?;
        let payload = merge(current.as_deref(), &row.payload)?;
        redis::hset(
            minutes_key(&row.connection),
            minute_field(row.at, &row.queue),
            payload,
        )
        .await?;
        redis::sadd(queues_key(&row.connection), &row.queue).await?;
    }
    Ok(())
}

async fn redis_minutes(since: i64) -> laravel::Result<Vec<MinuteRow>> {
    let connection = laravel::queue::manager().default_connection().to_owned();
    let rows = redis::hgetall(&minutes_key(&connection)).await?;
    let mut minutes = Vec::new();
    for (field, payload) in rows {
        let Some((at, queue)) = field.split_once(':') else {
            continue;
        };
        let Ok(at) = at.parse::<i64>() else {
            continue;
        };
        if at >= since {
            minutes.push(MinuteRow {
                at,
                connection: connection.clone(),
                queue: queue.to_owned(),
                payload,
            });
        }
    }
    minutes.sort_by_key(|row| row.at);
    Ok(minutes)
}

async fn prune_redis() -> laravel::Result<(u64, u64)> {
    let oldest = laravel::now()
        .minus(keep_seconds().seconds())
        .timestamp()
        .as_second();
    let connection = laravel::queue::manager().default_connection().to_owned();
    let mut removed_runs = 0_u64;
    for queue in redis_queues(&connection).await? {
        removed_runs += trim_redis_runs(&connection, &queue, oldest).await?;
    }
    prune_redis_minutes(&connection).await?;
    let workers = redis_worker_records().await?;
    let stale_before = laravel::now().minus(1_i64.days()).timestamp().as_second();
    let mut removed_workers = 0_u64;
    for worker in workers {
        if worker.last_seen_at.as_second() < stale_before {
            redis::hdel(REDIS_WORKERS, &worker.id).await?;
            removed_workers += 1;
        }
    }
    Ok((removed_runs, removed_workers))
}

async fn trim_redis_runs(connection: &str, queue: &str, oldest: i64) -> laravel::Result<u64> {
    let key = runs_key(connection, queue);
    let mut removed = 0_u64;
    loop {
        let tail = redis::lrange(&key, -1, -1).await?;
        let Some(payload) = tail.first() else {
            break;
        };
        let Ok(run) = serde_json::from_str::<RunRecord>(payload) else {
            redis::rpop(&key).await?;
            removed += 1;
            continue;
        };
        if run.finished_at.as_second() >= oldest {
            break;
        }
        redis::rpop(&key).await?;
        removed += 1;
    }
    let length = redis::llen(&key).await? as u64;
    if length > RUN_LIMIT {
        let mut redis = redis::default_connection()?;
        redis.ltrim(&key, 0, (RUN_LIMIT as isize) - 1).await?;
        removed += length - RUN_LIMIT;
    }
    Ok(removed)
}

async fn prune_redis_minutes(connection: &str) -> laravel::Result<()> {
    let cutoff = laravel::now().timestamp().as_second() - HISTORY_SECONDS;
    let rows = redis::hgetall(&minutes_key(connection)).await?;
    let stale: Vec<String> = rows
        .into_keys()
        .filter(|field| {
            field
                .split_once(':')
                .and_then(|(at, _)| at.parse::<i64>().ok())
                .is_none_or(|at| at < cutoff)
        })
        .collect();
    if stale.is_empty() {
        return Ok(());
    }
    let redis = redis::default_connection()?;
    let _: () = redis
        .pipeline(|pipe| {
            for field in &stale {
                pipe.hdel(minutes_key(connection), field).ignore();
            }
        })
        .await?;
    Ok(())
}
