use std::time::{Duration, UNIX_EPOCH};

use laravel::http::client;
use laravel::prelude::*;
use laravel::{Error, Result, db};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::Settings;

pub(crate) struct Api {
    client: client::Client,
    archive: client::Client,
}

impl Api {
    pub(crate) fn client(&self) -> &client::Client {
        &self.client
    }

    pub(crate) async fn after_bootstrap() -> Result<Option<Self>> {
        let config = laravel::config();
        let settings = config.section::<Settings>();
        if !settings.enabled || !settings.configured() || !has_snapshot().await? {
            return Ok(None);
        }
        let build = |timeout| {
            client::Client::new()
                .configure_transport(|builder| builder.redirect(reqwest::redirect::Policy::none()))
                .user_agent(&settings.agent)
                .timeout(timeout)
        };
        Ok(Some(Self {
            client: build(20.seconds()),
            archive: build(2.minutes()),
        }))
    }

    pub(crate) async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let mut body: Value = self.fetch(path).await?.ensure_successful()?.json()?;
        crate::nul::strip(&mut body);
        archive(path, &body).await?;
        serde_json::from_value(body)
            .map_err(|error| Error::msg(format!("Invalid crates.io response for {path}: {error}")))
    }

    pub(crate) async fn find<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>> {
        let response = self.fetch(path).await?;
        if response.status().as_u16() == 404 {
            return Ok(None);
        }
        let mut body: Value = response.ensure_successful()?.json()?;
        crate::nul::strip(&mut body);
        archive(path, &body).await?;
        serde_json::from_value(body)
            .map(Some)
            .map_err(|error| Error::msg(format!("Invalid crates.io response for {path}: {error}")))
    }

    async fn fetch(&self, path: &str) -> Result<client::Response> {
        take_request_slot().await?;
        let response = self
            .client
            .get(format!("https://crates.io/api/v1{path}"))
            .await?;
        if response.status().as_u16() == 429
            || (response.status().as_u16() == 503 && response.header("retry-after").is_some())
        {
            let delay = response
                .header("retry-after")
                .and_then(retry_after)
                .unwrap_or(60);
            db::query!(
                "UPDATE crates_io.api_requests SET next_at = greatest(next_at, clock_timestamp() + make_interval(secs => {delay}::bigint))"
            ).statement().await?;
        }
        Ok(response)
    }

    pub(crate) async fn download_day(
        &self,
        day: laravel::time::civil::Date,
    ) -> Result<Option<client::Response>> {
        let response = self
            .archive
            .get(format!(
                "https://static.crates.io/archive/version-downloads/{day}.csv"
            ))
            .await?;
        if response.status().as_u16() == 404 {
            return Ok(None);
        }
        Ok(Some(response.ensure_successful()?))
    }
}

/// Keeps every API response whole, so fields the typed tables do not model are never lost.
async fn archive(path: &str, body: &Value) -> Result<()> {
    db::query!(
        "INSERT INTO crates_io.api_responses (path, response, fetched_at) VALUES ({path}, {body}, now())
         ON CONFLICT (path) DO UPDATE SET response = excluded.response, fetched_at = excluded.fetched_at"
    )
    .statement()
    .await?;
    Ok(())
}

pub(crate) async fn has_snapshot() -> Result<bool> {
    Ok(
        db::query!("SELECT EXISTS (SELECT 1 FROM crates_io.dump_import)")
            .scalar()
            .await?
            .unwrap_or(false),
    )
}

async fn take_request_slot() -> Result<()> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        let claimed = db::query!(
            "UPDATE crates_io.api_requests SET next_at = clock_timestamp() + interval '1 second'
             WHERE next_at <= clock_timestamp()"
        )
        .statement()
        .await?;
        if claimed.rows_affected() != 0 {
            return Ok(());
        }
        let wait_ms: i64 = db::query!(
            "SELECT greatest(ceil(extract(epoch FROM next_at - clock_timestamp()) * 1000), 50)::bigint
             FROM crates_io.api_requests"
        )
        .scalar()
        .await?
        .unwrap_or(100);
        let wait = Duration::from_millis(u64::try_from(wait_ms).unwrap_or(100));
        if tokio::time::Instant::now() + wait > deadline {
            return Err(Error::msg(
                "crates.io request capacity is temporarily unavailable",
            ));
        }
        tokio::time::sleep(wait).await;
    }
}

fn retry_after(value: &str) -> Option<i64> {
    value.parse().ok().or_else(|| {
        let time = httpdate::parse_http_date(value).ok()?;
        let seconds = i64::try_from(time.duration_since(UNIX_EPOCH).ok()?.as_secs()).ok()?;
        Some((seconds - laravel::now().timestamp().as_second()).max(0))
    })
}
