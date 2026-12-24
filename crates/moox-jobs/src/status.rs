use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use laravel::container::resolve;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::config::{self, Profile};
use crate::failures::{self, Group};
use crate::metrics::{Rates, Sampler};
use crate::mode::Mode;
use crate::profile;
use crate::store::{self, WorkerRecord};
use crate::{control, recorder::RunRecord};

#[derive(Clone, Debug, Serialize, Deserialize)]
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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Totals {
    pub pending: u64,
    pub delayed: u64,
    pub reserved: u64,
    pub processed: Option<u64>,
    pub failed: Option<u64>,
    pub avg_ms: Option<u64>,
    pub oldest_seconds: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QueueRow {
    pub connection: String,
    pub queue: String,
    pub pending: Option<u64>,
    pub delayed: Option<u64>,
    pub reserved: Option<u64>,
    pub paused: bool,
    pub oldest_seconds: Option<i64>,
    pub rates: Option<Rates>,
}

impl QueueRow {
    pub fn stock(&self) -> Option<u64> {
        Some(self.pending? + self.delayed? + self.reserved?)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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

#[derive(Clone, Debug, Serialize, Deserialize)]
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

impl From<RunRecord> for Run {
    fn from(run: RunRecord) -> Self {
        Self {
            job_id: run.job_id,
            name: run.name,
            connection: run.connection,
            queue: run.queue,
            attempt: run.attempt,
            outcome: run.outcome,
            duration_ms: run.duration_ms,
            finished_at: stamp(run.finished_at),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FailedJob {
    pub job_id: String,
    pub name: String,
    pub connection: String,
    pub queue: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payload: String,
    pub error: String,
    pub failed_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Health {
    pub sampled_at: i64,
    pub stale: bool,
    pub dropped: u64,
    pub buffered: usize,
    pub flush_ms: u64,
    pub incidents: Vec<Incident>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Incident {
    pub at: i64,
    pub message: String,
}

impl Health {
    pub fn incident(&mut self, message: String) {
        self.incidents.insert(0, Incident { at: now(), message });
        self.incidents.truncate(32);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub overview: Overview,
    pub failed_jobs: Vec<FailedJob>,
    pub profile: Profile,
    pub health: Health,
    pub groups: Vec<Group>,
}

pub fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

#[derive(Default)]
pub struct Feed(Mutex<Option<(Instant, Snapshot)>>);

pub async fn snapshot() -> laravel::Result<Snapshot> {
    let feed = resolve::<Feed>().await?;
    let mut cache = feed.0.lock().await;
    if let Some((at, data)) = &*cache
        && at.elapsed() < Duration::from_secs(1)
    {
        return Ok(data.clone());
    }
    let current = match load().await {
        Ok(Some(mut data)) => {
            data.health.stale = now() - data.health.sampled_at > 10;
            data.profile = profile::current().await?;
            data
        }
        Ok(None) => {
            let current = capture(None, &BTreeSet::new()).await?;
            publish(&current).await?;
            current
        }
        Err(error) => {
            let Some((_, data)) = &mut *cache else {
                return Err(error);
            };
            data.health.stale = true;
            data.clone()
        }
    };
    *cache = Some((Instant::now(), current.clone()));
    Ok(current)
}

pub async fn sample() -> laravel::Result<()> {
    let snapshot = collect().await?;
    publish(&snapshot).await
}

pub async fn refresh() -> laravel::Result<Snapshot> {
    let feed = resolve::<Feed>().await?;
    let mut cache = feed.0.lock().await;
    let current = collect().await?;
    publish(&current).await?;
    *cache = Some((Instant::now(), current.clone()));
    Ok(current)
}

async fn collect() -> laravel::Result<Snapshot> {
    let previous = load().await?;
    let extra = BTreeSet::new();
    let mut snapshot = capture(previous, &extra).await?;
    let connection = snapshot.overview.connection.clone();
    let at = now();
    snapshot.health = store::load_health(&connection)
        .await?
        .and_then(|payload| serde_json::from_str(&payload).ok())
        .unwrap_or(snapshot.health);
    snapshot.health.stale = at - snapshot.health.sampled_at > 10;
    if snapshot.profile.capabilities.flow {
        let sampler = resolve::<Sampler>().await?;
        let mut window = sampler.window.lock().await;
        window.reload(at, &connection).await?;
        window.sample(
            at,
            &mut snapshot.overview.queues,
            store::counters(&connection).await?,
        );
        window.summarize(
            at,
            &mut snapshot.overview.totals,
            &mut snapshot.overview.queues,
        );
        window.persist_samples(&connection).await?;
    }
    snapshot.overview.recent = if snapshot.profile.capabilities.individual_runs {
        store::runs(25).await?.into_iter().map(Run::from).collect()
    } else {
        Vec::new()
    };
    Ok(snapshot)
}

pub async fn publish(snapshot: &Snapshot) -> laravel::Result<()> {
    let json = serde_json::to_string(snapshot).map_err(|e| laravel::Error::msg(e.to_string()))?;
    store::save_snapshot(&snapshot.overview.connection, &json).await
}

pub async fn load() -> laravel::Result<Option<Snapshot>> {
    let profile = profile::current().await?;
    let connection = laravel::queue::manager().default_connection().to_owned();
    let Some(mut data) = store::load_snapshot(&connection)
        .await?
        .and_then(|json| serde_json::from_str::<Snapshot>(&json).ok())
        .filter(|data| {
            data.profile.verbosity == profile.verbosity
                && data.overview.mode == Mode::current()
                && data.overview.connection == laravel::queue::manager().default_connection()
        })
    else {
        return Ok(None);
    };
    data.profile = profile;
    Ok(Some(data))
}

pub async fn capture(
    previous: Option<Snapshot>,
    extra: &BTreeSet<String>,
) -> laravel::Result<Snapshot> {
    let settings = config::settings();
    let profile = profile::current().await?;
    let mode = Mode::current();
    let manager = laravel::queue::manager();
    let connection = manager.default_connection().to_owned();
    let workers: Vec<_> = store::workers()
        .await?
        .into_iter()
        .map(worker_row)
        .collect();
    let mut names: BTreeSet<_> = settings.queues().into_iter().collect();
    names.insert(config::default_queue());
    names.extend(extra.iter().cloned());
    for worker in workers
        .iter()
        .filter(|w| w.alive && w.connection == connection)
    {
        names.extend(
            worker
                .queues
                .split(',')
                .filter(|q| !q.is_empty())
                .map(String::from),
        );
    }
    names.extend(store::known_queues(&connection).await.unwrap_or_default());
    let mut totals = Totals::default();
    let mut queues = Vec::with_capacity(names.len());
    let paused = control::all_paused().await?;
    let mut health = previous
        .as_ref()
        .map(|p| p.health.clone())
        .unwrap_or_default();
    health.stale = now() - health.sampled_at > 10;
    if let Some(data) = &previous
        && !health.stale
    {
        totals.processed = data.overview.totals.processed;
        totals.failed = data.overview.totals.failed;
        totals.avg_ms = data.overview.totals.avg_ms;
    }
    for queue in names {
        let sizes = manager.sizes(&connection, &queue).await.ok().flatten();
        let oldest_seconds = sizes
            .as_ref()
            .and_then(|s| s.oldest_pending)
            .map(|timestamp| (now() - timestamp.as_second()).max(0));
        let row = QueueRow {
            connection: connection.clone(),
            paused: paused || control::paused(&connection, &queue).await?,
            pending: sizes.as_ref().map(|s| s.pending),
            delayed: sizes.as_ref().map(|s| s.delayed),
            reserved: sizes.as_ref().map(|s| s.reserved),
            oldest_seconds,
            rates: previous
                .as_ref()
                .filter(|_| !health.stale)
                .and_then(|data| data.overview.queues.iter().find(|q| q.queue == queue))
                .and_then(|row| row.rates.clone()),
            queue,
        };
        totals.pending += row.pending.unwrap_or_default();
        totals.delayed += row.delayed.unwrap_or_default();
        totals.reserved += row.reserved.unwrap_or_default();
        totals.oldest_seconds = totals.oldest_seconds.max(oldest_seconds);
        queues.push(row);
    }
    let recent = if profile.capabilities.individual_runs {
        store::runs(25).await?.into_iter().map(Run::from).collect()
    } else {
        Vec::new()
    };
    let (failed, failed_jobs, groups) =
        failures::summary(profile.capabilities.failure_groups).await?;
    Ok(Snapshot {
        overview: Overview {
            mode,
            implemented: mode.implemented(),
            connection,
            totals,
            queues,
            workers,
            recent,
            failed,
            paused,
        },
        failed_jobs,
        profile,
        health,
        groups,
    })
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

fn stamp(value: Timestamp) -> String {
    value.strftime("%Y-%m-%d %H:%M:%S UTC").to_string()
}
