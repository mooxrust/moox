use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use laravel::container::Inject;
use laravel::event::{Event, listener};
use laravel::queue::events::{JobOutcome, JobProcessed};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::store::{self, WorkerRecord};

const MAX_BUFFERED: usize = 10_000;
const CHUNK: usize = 500;

#[derive(Clone)]
pub struct Recorder(Arc<Mutex<VecDeque<RunRecord>>>);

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
        Self(Arc::default())
    }

    fn push(&self, entry: RunRecord) {
        let mut entries = self.entries();
        if entries.len() == MAX_BUFFERED {
            entries.pop_front();
        }
        entries.push_back(entry);
    }

    fn take(&self) -> Vec<RunRecord> {
        self.entries().drain(..).collect()
    }

    fn put_back(&self, failed: Vec<RunRecord>) {
        let mut entries = self.entries();
        for entry in failed.into_iter().rev() {
            if entries.len() == MAX_BUFFERED {
                break;
            }
            entries.push_front(entry);
        }
    }

    fn entries(&self) -> MutexGuard<'_, VecDeque<RunRecord>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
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
pub async fn record(event: Event<JobProcessed>, recorder: Inject<Recorder>) -> laravel::Result<()> {
    recorder.push(RunRecord {
        job_id: event.job.id.to_string(),
        name: event.job.name.clone(),
        connection: event.job.connection.clone(),
        queue: event.job.queue.clone(),
        attempt: i64::from(event.job.attempt),
        outcome: outcome(event.outcome).to_owned(),
        duration_ms: i64::try_from(event.duration.as_millis()).unwrap_or(i64::MAX),
        finished_at: laravel::now().timestamp(),
    });
    Ok(())
}

pub async fn flush(recorder: Inject<Recorder>) -> laravel::Result<()> {
    let entries = recorder.take();
    for (index, chunk) in entries.chunks(CHUNK).enumerate() {
        if let Err(error) = store::write_runs(chunk).await {
            recorder.put_back(entries[index * CHUNK..].to_vec());
            return Err(error);
        }
    }
    Ok(())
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
