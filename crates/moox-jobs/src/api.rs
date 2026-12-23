use std::time::{Duration, Instant};

use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::time::ToSpan;
use tokio::sync::Mutex;

use crate::config;
use crate::control;
use crate::profile;
use crate::metrics::{self, Class, History};
use crate::status::{self, Overview, Run, Snapshot};
use crate::store::{self, RunQuery};

#[laravel::input]
#[validate(anyone)]
pub struct QueueTarget {
    pub queue: Option<String>,
    pub all: Option<bool>,
}

#[laravel::query]
pub struct HistoryQuery {
    pub minutes: Option<i64>,
}

#[laravel::query]
pub struct RunsQuery {
    pub page: Option<u64>,
    pub job_id: Option<String>,
    pub queue: Option<String>,
    pub slow: Option<bool>,
}

#[derive(Default)]
pub struct HistoryCache(Mutex<Option<(i64, Instant, History)>>);

#[derive(serde::Serialize)]
pub struct RunsPage {
    pub runs: Vec<Run>,
    pub more: bool,
}

pub async fn overview() -> laravel::Result<Json<Overview>> {
    Ok(Json(status::snapshot().await?.overview))
}

pub async fn snapshot() -> laravel::Result<Json<Snapshot>> {
    Ok(Json(status::snapshot().await?))
}

pub async fn stream() -> EventStream {
    EventStream::channel(async move |sender| {
        loop {
            sender.send(Json(status::snapshot().await?)).await?;
            laravel::task::sleep(2.seconds()).await;
        }
    })
    .without_end_event()
}

pub async fn history(
    Query(query): Query<HistoryQuery>,
    cache: laravel::container::Inject<HistoryCache>,
) -> laravel::Result<Json<History>> {
    let minutes = query.minutes.unwrap_or(60);
    if !matches!(minutes, 15 | 60 | 360 | 1440 | 10080) {
        laravel::abort!(422);
    }
    let profile = profile::current().await?;
    if !profile.capabilities.history {
        laravel::abort!(404);
    }
    {
        let guard = cache.0.lock().await;
        if let Some((cached, at, history)) = &*guard
            && *cached == minutes
            && at.elapsed() < Duration::from_secs(2)
        {
            return Ok(Json(history.clone()));
        }
    }
    let history = metrics::history(
        status::now(),
        laravel::queue::manager().default_connection(),
        minutes,
        profile.capabilities.percentiles,
    )
    .await?;
    *cache.0.lock().await = Some((minutes, Instant::now(), history.clone()));
    Ok(Json(history))
}

pub async fn classes() -> laravel::Result<Json<Vec<Class>>> {
    if !profile::current().await?.capabilities.classes {
        laravel::abort!(404);
    }
    Ok(Json(
        metrics::classes(
            status::now(),
            laravel::queue::manager().default_connection(),
        )
        .await?,
    ))
}

pub async fn runs(Query(query): Query<RunsQuery>) -> laravel::Result<Json<RunsPage>> {
    if !profile::current().await?.capabilities.individual_runs {
        laravel::abort!(404);
    }
    if let Some(job_id) = &query.job_id
        && !control::valid_id(job_id)
    {
        laravel::abort!(422);
    }
    let (runs, more) = store::find_runs(&RunQuery {
        connection: laravel::queue::manager().default_connection().to_owned(),
        queue: query.queue.filter(|queue| !queue.is_empty()),
        job_id: query.job_id.filter(|job_id| !job_id.is_empty()),
        slow: query.slow.unwrap_or(false),
        page: query.page.unwrap_or(1),
    })
    .await?;
    Ok(Json(RunsPage {
        runs: runs.into_iter().map(Run::from).collect(),
        more,
    }))
}

pub async fn forget(Params(id): Params<String>) -> laravel::Result<Json<Overview>> {
    if !control::valid_id(&id) {
        laravel::abort!(404);
    }
    if !control::forget(&id).await? {
        laravel::abort!(404);
    }
    refresh().await
}

pub async fn pause(Valid(target): Valid<QueueTarget>) -> laravel::Result<Json<Overview>> {
    apply_pause(target, true).await
}

pub async fn resume(Valid(target): Valid<QueueTarget>) -> laravel::Result<Json<Overview>> {
    apply_pause(target, false).await
}

pub async fn restart() -> laravel::Result<Json<Overview>> {
    control::restart().await?;
    refresh().await
}

#[laravel::input]
#[validate(anyone)]
pub struct ProfileUpdate {
    pub verbosity: u8,
    pub density: u8,
}

pub async fn profile(Valid(update): Valid<ProfileUpdate>) -> laravel::Result<Json<Snapshot>> {
    if crate::config::profile(update.verbosity, update.density).is_err() {
        laravel::abort!(422);
    }
    profile::save(update.verbosity, update.density).await?;
    Ok(Json(status::refresh().await?))
}

async fn apply_pause(target: QueueTarget, pause: bool) -> laravel::Result<Json<Overview>> {
    if target.all.unwrap_or(false) {
        if pause {
            control::pause_all().await?;
        } else {
            control::resume_all().await?;
        }
        return refresh().await;
    }
    let connection = laravel::queue::manager().default_connection().to_owned();
    let queue = target
        .queue
        .filter(|queue| !queue.is_empty())
        .unwrap_or_else(config::default_queue);
    if pause {
        control::pause(&connection, &queue).await?;
    } else {
        control::resume(&connection, &queue).await?;
    }
    refresh().await
}

async fn refresh() -> laravel::Result<Json<Overview>> {
    Ok(Json(status::refresh().await?.overview))
}
