use laravel::prelude::*;
use serde_json::Value;
use subtle::ConstantTimeEq;

use crate::{
    Settings,
    status::{self, Identity, QueueStatus},
};

pub async fn core(request: Request) -> laravel::Result<Json<Identity>> {
    let config = laravel::config();
    let settings = config.section::<Settings>();
    if settings.token.is_empty() {
        if !config.app.env.is_local()
            && config.app.env != laravel::config::app::Environment::Testing
        {
            return Err(laravel::abort(503));
        }
    } else if !bool::from(
        request
            .bearer_token()
            .unwrap_or("")
            .as_bytes()
            .ct_eq(settings.token.as_bytes()),
    ) {
        return Err(laravel::abort(401));
    }
    Ok(Json(status::identity().await?))
}

pub async fn status() -> laravel::Result<Json<QueueStatus>> {
    Ok(Json(status::queues().await?))
}

pub async fn sources() -> laravel::Result<Json<Value>> {
    Ok(Json(status::dashboard().await?))
}

pub async fn source(Params(source): Params<String>) -> laravel::Result<Json<Value>> {
    status::source(&source)
        .await?
        .map(Json)
        .ok_or_else(|| laravel::abort(404))
}

pub async fn queues() -> laravel::Result<Json<QueueStatus>> {
    Ok(Json(status::queues().await?))
}
