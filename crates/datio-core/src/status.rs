use laravel::{Result, db, time::Timestamp};
use serde::Serialize;
use serde_json::Value;

use crate::{Settings, store};

#[derive(Clone, Debug, Serialize)]
pub struct QueueStatus {
    pub waiting: i64,
    pub running: i64,
    pub failed: i64,
    pub avg_ms: Option<f64>,
}

#[derive(Serialize)]
pub struct Identity {
    pub id: String,
    pub name: String,
    pub roles: Vec<String>,
    pub activity: &'static str,
    pub status: &'static str,
    pub observed_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct PlatformObservation {
    observed_at: Option<Timestamp>,
    degraded: bool,
    active: bool,
    paused: bool,
    missing: bool,
}

pub async fn identity() -> Result<Identity> {
    let config = laravel::config();
    let settings = config.section::<Settings>();
    let platform = &settings.platform_id;
    let before = laravel::now().timestamp().as_second() - i64::from(settings.stale_seconds);
    let result = db::query!(
        "SELECT max(observed_at) AS observed_at,
           coalesce(bool_or(enabled AND (health IN ('degraded','failed') OR collection_error_at IS NOT NULL
                           OR extract(epoch FROM collected_at) < {before})),false) AS degraded,
           coalesce(bool_or(enabled AND mode IN ('initializing','backfilling','backlog','datadump')),false) AS active,
           coalesce(bool_or(enabled AND mode='paused'),false) AS paused,
           coalesce(bool_or(enabled AND (collected_at IS NULL OR health='unknown')),false) AS missing
         FROM datio.source_statuses WHERE platform_id={platform}::uuid"
    ).select_one_as::<PlatformObservation>().await;
    let row = match result {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(unavailable(settings)),
        Err(error) => {
            laravel::report(error);
            return Ok(unavailable(settings));
        }
    };
    Ok(Identity {
        id: settings.platform_id.clone(),
        name: settings.name.clone(),
        roles: settings.roles.clone(),
        activity: if row.active {
            "syncing"
        } else if row.paused {
            "paused"
        } else {
            "idle"
        },
        status: if row.degraded {
            "degraded"
        } else if row.missing {
            "unknown"
        } else {
            "ok"
        },
        observed_at: row.observed_at,
    })
}

fn unavailable(settings: &Settings) -> Identity {
    Identity {
        id: settings.platform_id.clone(),
        name: settings.name.clone(),
        roles: settings.roles.clone(),
        activity: "unknown",
        status: "unavailable",
        observed_at: None,
    }
}

pub async fn dashboard() -> Result<Value> {
    let config = laravel::config();
    let settings = config.section::<Settings>();
    let platform = (!settings.roles.iter().any(|role| role == "central"))
        .then_some(settings.platform_id.as_str());
    Ok(serde_json::json!({
        "platform": identity().await?,
        "stale_after_seconds": settings.stale_seconds,
        "sources": store::read(None, platform).await?,
    }))
}

pub async fn source(key: &str) -> Result<Option<Value>> {
    let config = laravel::config();
    let settings = config.section::<Settings>();
    let platform = (!settings.roles.iter().any(|role| role == "central"))
        .then_some(settings.platform_id.as_str());
    let rows = store::read(Some(key), platform).await?;
    if rows.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        serde_json::json!({"source_key":key,"observations":rows,"stale_after_seconds":settings.stale_seconds}),
    ))
}

pub async fn queues() -> Result<QueueStatus> {
    let (waiting, running): (i64, i64) = db::query!(
        "SELECT count(*) FILTER (WHERE reserved_at IS NULL), count(*) FILTER (WHERE reserved_at IS NOT NULL) FROM jobs"
    ).select_one_as().await?.unwrap_or((0,0));
    let failed = db::query!("SELECT count(*) FROM failed_jobs")
        .scalar()
        .await?
        .unwrap_or(0);
    Ok(QueueStatus {
        waiting,
        running,
        failed,
        avg_ms: None,
    })
}
