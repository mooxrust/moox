use laravel::prelude::*;

use crate::status::{self, Dashboard, QueueStatus, SourceStatus};

pub async fn status() -> laravel::Result<Json<QueueStatus>> {
    Ok(Json(status::queues().await?))
}

pub async fn sources() -> laravel::Result<Json<Dashboard>> {
    Ok(Json(status::dashboard().await?))
}

pub async fn source(source: String) -> laravel::Result<Json<SourceStatus>> {
    match status::source(&source).await? {
        Some(status) => Ok(Json(status)),
        None => Err(laravel::abort(404)),
    }
}

pub async fn queues() -> laravel::Result<Json<QueueStatus>> {
    Ok(Json(status::queues().await?))
}
