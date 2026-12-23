use std::collections::{BTreeMap, BTreeSet};

use laravel::config::queue::FailedJobs;
use laravel::db::{self, col};
use serde::Serialize;

use crate::config;
use crate::control;
use crate::mode::Mode;
use crate::store::{self, WorkerRecord};

#[derive(Clone, Debug, Serialize)]
pub struct Overview {
    pub mode: Mode,
    pub implemented: bool,
    pub connection: String,
    pub totals: Totals,
    pub queues: Vec<QueueRow>,
    pub workers: Vec<Worker>,
    pub recent: Vec<Run>,
    pub failed: u64,
    pub paused: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Totals {
    pub pending: u64,
    pub delayed: u64,
    pub reserved: u64,
    pub processed: u64,
    pub failed: u64,
    pub avg_ms: Option<i64>,
    pub oldest_seconds: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct QueueRow {
    pub connection: String,
    pub queue: String,
    pub pending: Option<u64>,
    pub delayed: Option<u64>,
    pub reserved: Option<u64>,
    pub paused: bool,
    pub oldest_seconds: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Worker {
    pub id: String,
    pub host: String,
    pub pid: i64,
    pub connection: String,
    pub queues: String,
    pub alive: bool,
    pub started_at: String,
    pub last_seen_at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Run {
    pub job_id: String,
    pub name: String,
    pub connection: String,
    pub queue: String,
    pub attempt: i64,
    pub outcome: String,
    pub duration_ms: i64,
    pub finished_at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FailedJob {
    pub job_id: String,
    pub name: String,
    pub connection: String,
    pub queue: String,
    pub payload: String,
    pub error: String,
    pub failed_at: laravel::time::Timestamp,
}

#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub overview: Overview,
    pub failed_jobs: Vec<FailedJob>,
}

#[derive(Clone, Debug, db::FromRow)]
struct FailedRow {
    job_id: String,
    connection: String,
    queue: String,
    payload: String,
    error: String,
    failed_at: laravel::time::Timestamp,
}

#[derive(Clone, Debug, db::FromRow)]
struct OldestRow {
    queue: String,
    oldest: laravel::time::Timestamp,
}

pub async fn overview() -> laravel::Result<Overview> {
    let mode = Mode::current();
    let manager = laravel::queue::manager();
    let connection = manager.default_connection().to_owned();
    let queues = queues(&connection).await?;
    let workers = workers().await?;
    let recent = recent().await?;
    let failed = failed_count().await?;
    let processed = recent.len() as u64;
    let failed_runs = recent.iter().filter(|run| run.outcome == "failed").count() as u64;
    let avg_ms = average_ms(&recent);
    let pending = queues.iter().map(|queue| queue.pending.unwrap_or(0)).sum();
    let delayed = queues.iter().map(|queue| queue.delayed.unwrap_or(0)).sum();
    let reserved = queues.iter().map(|queue| queue.reserved.unwrap_or(0)).sum();
    let oldest_seconds = queues.iter().filter_map(|queue| queue.oldest_seconds).max();
    Ok(Overview {
        mode,
        implemented: mode.implemented(),
        connection,
        totals: Totals {
            pending,
            delayed,
            reserved,
            processed,
            failed: failed_runs,
            avg_ms,
            oldest_seconds,
        },
        queues,
        workers,
        recent,
        failed,
        paused: control::all_paused().await?,
    })
}

pub async fn snapshot() -> laravel::Result<Snapshot> {
    Ok(Snapshot {
        overview: overview().await?,
        failed_jobs: failed_jobs().await?,
    })
}

pub async fn failed_jobs() -> laravel::Result<Vec<FailedJob>> {
    let Some(query) = failed_query() else {
        return Ok(Vec::new());
    };
    if !has_failed_table().await? {
        return Ok(Vec::new());
    }
    let rows: Vec<FailedRow> = query
        .order_by(col("failed_at").desc())
        .limit(50)
        .get()
        .await?;
    Ok(rows.into_iter().map(failed_job).collect())
}

async fn queues(connection: &str) -> laravel::Result<Vec<QueueRow>> {
    let manager = laravel::queue::manager();
    let mut names = BTreeSet::new();
    for queue in config::settings().queues() {
        names.insert(queue);
    }
    names.insert(config::default_queue());
    for worker in store::workers().await.unwrap_or_default() {
        for queue in worker.queues.split(',') {
            if !queue.is_empty() {
                names.insert(queue.to_owned());
            }
        }
    }
    for run in store::runs(50).await.unwrap_or_default() {
        names.insert(run.queue);
    }
    let oldest = oldest_pending().await.unwrap_or_default();
    let now = laravel::now().timestamp().as_second();
    let mut rows = Vec::new();
    for queue in names {
        let sizes = manager.sizes(connection, &queue).await.ok().flatten();
        let oldest_seconds = oldest
            .get(&queue)
            .map(|oldest| now.saturating_sub(oldest.as_second()).max(0));
        rows.push(QueueRow {
            pending: sizes.as_ref().map(|sizes| sizes.pending),
            delayed: sizes.as_ref().map(|sizes| sizes.delayed),
            reserved: sizes.as_ref().map(|sizes| sizes.reserved),
            paused: control::paused(connection, &queue).await?,
            oldest_seconds,
            connection: connection.to_owned(),
            queue,
        });
    }
    Ok(rows)
}

async fn oldest_pending() -> laravel::Result<BTreeMap<String, laravel::time::Timestamp>> {
    if Mode::current() != Mode::Database {
        return Ok(BTreeMap::new());
    }
    if !has_jobs_table().await? {
        return Ok(BTreeMap::new());
    }
    let rows = db::query!(
        "SELECT queue, min(created_at) AS oldest FROM jobs WHERE reserved_at IS NULL AND available_at <= CURRENT_TIMESTAMP GROUP BY queue"
    )
    .select_as::<OldestRow>()
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.queue, row.oldest))
        .collect())
}

async fn workers() -> laravel::Result<Vec<Worker>> {
    Ok(store::workers()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(worker_row)
        .collect())
}

async fn recent() -> laravel::Result<Vec<Run>> {
    Ok(store::runs(25)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|run| Run {
            job_id: run.job_id,
            name: run.name,
            connection: run.connection,
            queue: run.queue,
            attempt: run.attempt,
            outcome: run.outcome,
            duration_ms: run.duration_ms,
            finished_at: stamp(run.finished_at),
        })
        .collect())
}

fn worker_row(worker: WorkerRecord) -> Worker {
    Worker {
        alive: store::alive(worker.last_seen_at),
        started_at: stamp(worker.started_at),
        last_seen_at: stamp(worker.last_seen_at),
        id: worker.id,
        host: worker.host,
        pid: worker.pid,
        connection: worker.connection,
        queues: worker.queues,
    }
}

fn failed_job(row: FailedRow) -> FailedJob {
    FailedJob {
        name: job_name(&row.payload),
        job_id: row.job_id,
        connection: row.connection,
        queue: row.queue,
        payload: row.payload,
        error: row.error,
        failed_at: row.failed_at,
    }
}

fn job_name(payload: &str) -> String {
    serde_json::from_str::<serde_json::Value>(payload)
        .ok()
        .and_then(|value| {
            value
                .get("job")
                .and_then(|job| job.as_str())
                .map(str::to_owned)
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Job".to_owned())
}

fn average_ms(runs: &[Run]) -> Option<i64> {
    if runs.is_empty() {
        None
    } else {
        let total: i64 = runs.iter().map(|run| run.duration_ms).sum();
        Some(total / i64::try_from(runs.len()).unwrap_or(1))
    }
}

async fn failed_count() -> laravel::Result<u64> {
    let Some(query) = failed_query() else {
        return Ok(0);
    };
    if !has_failed_table().await? {
        return Ok(0);
    }
    query.count().await
}

fn failed_query() -> Option<db::Builder> {
    match &laravel::config().queue.failed {
        FailedJobs::Database(table) => {
            let query = db::table(table.table.clone());
            Some(match &table.connection {
                Some(connection) => query.connection(connection.clone()),
                None => query,
            })
        }
        _ => None,
    }
}

async fn has_failed_table() -> laravel::Result<bool> {
    let table = match &laravel::config().queue.failed {
        FailedJobs::Database(table) => table.table.clone(),
        _ => return Ok(false),
    };
    laravel::db::default_connection()?
        .schema()
        .has_table(&table)
        .await
}

async fn has_jobs_table() -> laravel::Result<bool> {
    laravel::db::default_connection()?
        .schema()
        .has_table("jobs")
        .await
}

fn stamp(value: laravel::time::Timestamp) -> String {
    value.strftime("%Y-%m-%d %H:%M:%S UTC").to_string()
}
