use laravel::prelude::*;

use crate::config;
use crate::control;

#[laravel::query]
pub struct TickQuery {
    pub token: Option<String>,
    pub timeout: Option<u64>,
}

pub async fn work(Query(query): Query<TickQuery>) -> laravel::Result<String> {
    let settings = config::settings();
    if !settings.tick_enabled {
        laravel::abort!(404);
    }
    if query.token.as_deref() != Some(settings.tick_token.as_str()) {
        laravel::abort!(403);
    }
    control::tick(query.timeout.unwrap_or(60)).await
}
