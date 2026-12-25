use std::time::{Duration, Instant};

use bytes::Bytes;
use futures_util::{StreamExt, stream};
use laravel::db::Json;
use laravel::queue::{Queueable, job};
use laravel::time::civil::Date;
use laravel::{Error, Result, db};
use serde::Serialize;

use crate::api::Api;

const ARCHIVE_CONCURRENCY: usize = 8;
const ARCHIVE_BUDGET: Duration = Duration::from_secs(16 * 60);
const ARCHIVE_BATCH: usize = 50_000;
const DOWNLOAD_ATTEMPTS: u32 = 3;

#[derive(Queueable)]
pub struct RefreshDownloadArchive;

#[derive(Serialize)]
struct DayRow {
    version_id: i32,
    downloads: i32,
}

enum DayResult {
    Data(Bytes),
    Missing,
    Stop,
}

#[job(queue = "crates-io", unique_for = 2.hours(), tries = 3, backoff = 5.minutes(), timeout = 20.minutes())]
impl RefreshDownloadArchive {
    pub async fn handle(self) -> Result<()> {
        let Some(api) = Api::after_bootstrap().await? else {
            return Ok(());
        };
        let dates: Vec<String> = db::query!(
            "WITH bounds AS (
                 SELECT coalesce((s.through_at AT TIME ZONE 'UTC')::date - 1,
                                 (d.snapshot_at AT TIME ZONE 'UTC')::date - 92) AS start
                 FROM crates_io.dump_import d
                 LEFT JOIN crates_io.sync_state s ON s.name='download-archive'
             )
             SELECT (start - n)::text AS date
             FROM bounds CROSS JOIN LATERAL
                  generate_series(0, (start - DATE '2014-11-11')::integer) AS n
             WHERE start >= DATE '2014-11-11'
             ORDER BY n"
        )
        .select_as()
        .await?;
        if dates.is_empty() {
            return Ok(());
        }
        let started = Instant::now();
        let deadline = started + ARCHIVE_BUDGET;
        let mut days = stream::iter(dates.into_iter().map(|date| {
            let api = &api;
            async move {
                let day: Date = date
                    .parse()
                    .map_err(|error| Error::msg(format!("Invalid archive date: {error}")))?;
                Ok::<_, Error>((day, download(api, day, deadline).await?))
            }
        }))
        .buffered(ARCHIVE_CONCURRENCY);
        loop {
            if started.elapsed() >= ARCHIVE_BUDGET {
                break;
            }
            let Some(result) = days.next().await else {
                break;
            };
            let (day, result) = result?;
            match result {
                DayResult::Data(bytes) => {
                    if !store_day(day, &bytes).await? {
                        break;
                    }
                }
                DayResult::Missing => mark_missing_day(day).await?,
                DayResult::Stop => break,
            }
        }
        Ok(())
    }
}

async fn download(api: &Api, day: Date, deadline: Instant) -> Result<DayResult> {
    let mut attempt = 0;
    loop {
        if Instant::now() >= deadline {
            return Ok(DayResult::Stop);
        }
        attempt += 1;
        match api.download_day(day).await {
            Ok(Some(response)) if response.bytes().is_empty() => {
                return Err(Error::msg(format!("Empty crates.io archive for {day}")));
            }
            Ok(Some(response)) => return Ok(DayResult::Data(response.bytes().clone())),
            Ok(None) => return Ok(DayResult::Missing),
            Err(_) if Instant::now() >= deadline => return Ok(DayResult::Stop),
            Err(_) if attempt < DOWNLOAD_ATTEMPTS => {
                tokio::time::sleep(Duration::from_secs(u64::from(attempt))).await;
            }
            Err(error) => return Err(error),
        }
    }
}

async fn mark_missing_day(day: Date) -> Result<()> {
    let now = laravel::now().timestamp();
    db::query!(
        "WITH missing AS (INSERT INTO crates_io.missing_download_days (date)
         VALUES ({day}) ON CONFLICT DO NOTHING)
         INSERT INTO crates_io.sync_state (name,through_at,finished_at) VALUES ('download-archive', {day}::date::timestamp AT TIME ZONE 'UTC', {now})
         ON CONFLICT (name) DO UPDATE SET through_at=excluded.through_at, finished_at=excluded.finished_at"
    )
    .statement()
    .await?;
    Ok(())
}

async fn store_day(day: Date, bytes: &[u8]) -> Result<bool> {
    let rows = parse_day(day, bytes)?;
    db::transaction(async |_| {
        let writable: Option<bool> = db::query!("SELECT pg_try_advisory_xact_lock_shared(1940317, 2)")
            .scalar()
            .await?;
        if writable != Some(true) {
            return Ok(false);
        }
        for batch in rows.chunks(ARCHIVE_BATCH) {
            let content = Json(batch);
            db::query!(
                "INSERT INTO crates_io.version_downloads (version_id, date, downloads)
                 SELECT version_id, {day}::date, downloads
                 FROM jsonb_to_recordset({content}::jsonb) r(version_id integer, downloads integer)
                 ORDER BY version_id
                 ON CONFLICT (version_id, date) DO UPDATE SET downloads=excluded.downloads"
            )
            .statement()
            .await?;
        }
        let now = laravel::now().timestamp();
        db::query!(
            "INSERT INTO crates_io.sync_state (name, through_at, finished_at)
             VALUES ('download-archive', {day}::date::timestamp AT TIME ZONE 'UTC', {now})
             ON CONFLICT (name) DO UPDATE SET through_at=excluded.through_at, finished_at=excluded.finished_at"
        )
        .statement()
        .await?;
        Ok(true)
    })
    .await
}

fn parse_day(day: Date, bytes: &[u8]) -> Result<Vec<DayRow>> {
    let text = std::str::from_utf8(bytes).map_err(|error| {
        Error::msg(format!(
            "Invalid crates.io download archive for {day}: {error}"
        ))
    })?;
    let mut lines = text.lines();
    if lines.next() != Some("version_id,downloads") {
        return Err(Error::msg(format!(
            "Unexpected crates.io download archive columns for {day}"
        )));
    }
    let mut rows = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (version_id, downloads) = line.split_once(',').ok_or_else(|| {
            Error::msg(format!(
                "Invalid crates.io download archive row for {day}: {line}"
            ))
        })?;
        let version_id = version_id.parse::<i32>().map_err(|error| {
            Error::msg(format!(
                "Invalid version_id in crates.io download archive for {day}: {error}"
            ))
        })?;
        let downloads = downloads.parse::<i32>().map_err(|error| {
            Error::msg(format!(
                "Invalid downloads in crates.io download archive for {day}: {error}"
            ))
        })?;
        rows.push(DayRow {
            version_id,
            downloads,
        });
    }
    rows.sort_unstable_by_key(|row| row.version_id);
    Ok(rows)
}
