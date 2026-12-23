use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

use laravel::container::Inject;
use laravel::event::{Event, listener};
use laravel::queue::events::{JobOutcome, JobProcessed};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::metrics::{Minutes, minute};
use crate::profile;
use crate::status::{self, Health};
use crate::store::{self, WorkerRecord};

const MAX_BUFFERED: usize = 10_000;
const PER_QUEUE: usize = 1000;

#[derive(Default)]
pub struct Recorder {
    pending: Mutex<Pending>,
    collector: tokio::sync::Mutex<Collector>,
}

#[derive(Default)]
struct Collector {
    health: Option<Health>,
    failed: bool,
}

#[derive(Default)]
struct Pending {
    minutes: Minutes,
    runs: BTreeMap<String, VecDeque<RunRecord>>,
    count: usize,
    dropped: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, laravel::db::FromRow)]
pub struct RunRecord {
    pub job_id: String,
    pub name: String,
    pub connection: String,
    pub queue: String,
    pub attempt: i64,
    pub outcome: String,
    pub duration_ms: i64,
    pub finished_at: Timestamp,
}

impl Recorder {
    pub fn new() -> Self {
        Self::default()
    }

    fn pending(&self) -> MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Pending {
    fn push(&mut self, entry: RunRecord) {
        let runs = self.runs.entry(entry.queue.clone()).or_default();
        if runs.len() >= PER_QUEUE {
            runs.pop_front();
            self.count -= 1;
            self.dropped += 1;
        }
        if self.count >= MAX_BUFFERED {
            self.dropped += 1;
            return;
        }
        self.count += 1;
        runs.push_back(entry);
    }
}

pub async fn observe_confirmed_dispatch_total(queue: &str, total: u64) -> laravel::Result<()> {
    if laravel::container::resolve::<Recorder>().await.is_err() {
        return Ok(());
    }
    if profile::current().await?.verbosity < 2 {
        return Ok(());
    }
    let connection = laravel::queue::manager().default_connection().to_owned();
    store::write_counter(&connection, queue, total).await
}

pub fn outcome(outcome: JobOutcome) -> &'static str {
    match outcome {
        JobOutcome::Succeeded => "succeeded",
        JobOutcome::Released => "released",
        JobOutcome::Deleted => "deleted",
        JobOutcome::Debounced => "debounced",
        JobOutcome::MissingModels => "missing_models",
        JobOutcome::Retrying => "retrying",
        JobOutcome::Failed => "failed",
        _ => "other",
    }
}

#[listener]
pub async fn record(event: Event<JobProcessed>) -> laravel::Result<()> {
    let Ok(recorder) = laravel::container::resolve::<Recorder>().await else {
        return Ok(());
    };
    let verbosity = profile::current().await?.verbosity;
    if verbosity < 2 {
        return Ok(());
    }
    let finished_at = laravel::now().timestamp();
    let ms = i64::try_from(event.duration.as_millis()).unwrap_or(i64::MAX);
    let result = outcome(event.outcome);
    let mut pending = recorder.pending();
    let at = minute(finished_at.as_second());
    if pending
        .minutes
        .first_key_value()
        .is_some_and(|((time, _), _)| *time < at - 3600)
    {
        pending.minutes.retain(|(time, _), _| *time >= at - 3600);
        pending.dropped += 1;
    }
    pending
        .minutes
        .entry((at, event.job.queue.clone()))
        .or_default()
        .record(
            result,
            ms as u64,
            (verbosity == 3).then_some(&event.job.name),
        );
    if verbosity < 3 {
        return Ok(());
    }
    pending.push(RunRecord {
        job_id: event.job.id.to_string(),
        name: event.job.name.clone(),
        connection: event.job.connection.clone(),
        queue: event.job.queue.clone(),
        attempt: i64::from(event.job.attempt),
        outcome: result.to_owned(),
        duration_ms: ms,
        finished_at,
    });
    Ok(())
}

pub async fn flush(recorder: Inject<Recorder>) -> laravel::Result<()> {
    let mut collector = recorder.collector.lock().await;
    if let Err(error) = collector.persist(&recorder).await {
        collector.failed = true;
        return Err(error);
    }
    Ok(())
}

impl Collector {
    async fn persist(&mut self, recorder: &Recorder) -> laravel::Result<()> {
        let started = Instant::now();
        let at = status::now();
        let profile = profile::current().await?;
        let connection = laravel::queue::manager().default_connection().to_owned();
        if self.health.is_none() {
            self.health = store::load_health(&connection)
                .await?
                .and_then(|payload| serde_json::from_str(&payload).ok());
        }
        let mut batch = std::mem::take(&mut *recorder.pending());
        let health = self.health.get_or_insert_default();
        if self.failed {
            health.incident("Collector recovered after a failed sample".to_owned());
            self.failed = false;
        }
        if health.sampled_at > 0 && at - health.sampled_at > 10 {
            health.incident(format!("No sample for {}s", at - health.sampled_at));
        }
        if profile.capabilities.flow
            && let Err(error) =
                crate::metrics::persist_events(&connection, batch.minutes.clone()).await
        {
            recorder.pending().dropped += batch.count as u64 + batch.dropped;
            return Err(error);
        }
        if batch.count > 0 {
            let mut runs: Vec<_> = batch.runs.into_values().flatten().collect();
            runs.sort_by_key(|run| run.finished_at);
            if store::write_runs(&runs).await.is_err() {
                batch.dropped += runs.len() as u64;
            }
        }
        if batch.dropped > 0 {
            health.incident(format!("Dropped {} monitoring records", batch.dropped));
            health.dropped += batch.dropped;
        }
        health.incidents.retain(|entry| at - entry.at <= 604800);
        health.buffered = recorder.pending().count;
        health.flush_ms = started.elapsed().as_millis() as u64;
        let worker = laravel::foundation::host().is_some_and(|host| host.is_worker());
        if worker || health.buffered > 0 || batch.count > 0 {
            health.sampled_at = at;
            health.stale = false;
            store::save_health(
                &connection,
                &serde_json::to_string(health)
                    .map_err(|error| laravel::Error::msg(error.to_string()))?,
            )
            .await?;
        }
        Ok(())
    }
}

pub async fn heartbeat() -> laravel::Result<()> {
    static STARTED_AT: OnceLock<Timestamp> = OnceLock::new();

    let Some(laravel::foundation::Host::Worker { connection, queues }) =
        laravel::foundation::host()
    else {
        return Ok(());
    };
    let host = host_name();
    let pid = std::process::id();
    let now = laravel::now().timestamp();
    let started_at = *STARTED_AT.get_or_init(|| now);
    store::write_worker(&WorkerRecord {
        id: format!("{host}:{pid}"),
        host,
        pid: i64::from(pid),
        connection,
        queues: queues.join(","),
        started_at,
        last_seen_at: now,
    })
    .await
}

pub fn host_name() -> String {
    ["HOSTNAME", "COMPUTERNAME"]
        .into_iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "worker".to_owned())
}
