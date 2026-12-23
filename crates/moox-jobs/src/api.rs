use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::config;
use crate::control;
use crate::status::{self, FailedJob, Overview, Snapshot};

#[laravel::input]
#[validate(anyone)]
pub struct QueueTarget {
    pub queue: Option<String>,
    pub all: Option<bool>,
}

pub async fn overview() -> laravel::Result<Json<Overview>> {
    Ok(Json(status::overview().await?))
}

pub async fn failed() -> laravel::Result<Json<Vec<FailedJob>>> {
    Ok(Json(status::failed_jobs().await?))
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

pub async fn retry(Params(id): Params<String>) -> laravel::Result<Json<Overview>> {
    if !control::valid_id(&id) {
        laravel::abort!(404);
    }
    control::retry(&[&id]).await?;
    overview().await
}

pub async fn retry_all() -> laravel::Result<Json<Overview>> {
    control::retry(&["all"]).await?;
    overview().await
}

pub async fn forget(Params(id): Params<String>) -> laravel::Result<Json<Overview>> {
    if !control::valid_id(&id) {
        laravel::abort!(404);
    }
    if !control::forget(&id).await? {
        laravel::abort!(404);
    }
    overview().await
}

pub async fn pause(Valid(target): Valid<QueueTarget>) -> laravel::Result<Json<Overview>> {
    apply_pause(target, true).await
}

pub async fn resume(Valid(target): Valid<QueueTarget>) -> laravel::Result<Json<Overview>> {
    apply_pause(target, false).await
}

pub async fn restart() -> laravel::Result<Json<Overview>> {
    control::restart().await?;
    overview().await
}

async fn apply_pause(target: QueueTarget, pause: bool) -> laravel::Result<Json<Overview>> {
    if target.all.unwrap_or(false) {
        if pause {
            control::pause_all().await?;
        } else {
            control::resume_all().await?;
        }
        return overview().await;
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
    overview().await
}
