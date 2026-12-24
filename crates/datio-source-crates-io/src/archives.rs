use laravel::queue::{Queueable, job};
use laravel::time::civil::Date;
use laravel::{Error, Result, db};
use serde::{Deserialize, Serialize};

use crate::api::Api;

#[derive(Queueable)]
pub struct RefreshDownloadArchive;

#[derive(Deserialize, Serialize)]
struct DayRow {
    version_id: i32,
    downloads: i32,
}

#[job(queue = "crates-io", unique_for = 2.hours(), tries = 3, backoff = 5.minutes(), timeout = 20.minutes())]
impl RefreshDownloadArchive {
    pub async fn handle(self) -> Result<()> {
        let Some(api) = Api::after_bootstrap().await? else {
            return Ok(());
        };
        for _ in 0..7 {
            let date: String = db::query!(
                "SELECT coalesce((s.through_at AT TIME ZONE 'UTC')::date - 1,
                                 (d.snapshot_at AT TIME ZONE 'UTC')::date - 91)::text
                 FROM crates_io.dump_import d LEFT JOIN crates_io.sync_state s ON s.name='download-archive'"
            )
            .scalar()
            .await?
            .ok_or_else(|| Error::msg("Missing crates.io snapshot"))?;
            if date.as_str() < "2014-11-11" {
                return Ok(());
            }
            let day: Date = date
                .parse()
                .map_err(|error| Error::msg(format!("Invalid archive date: {error}")))?;
            match api.download_day(day).await? {
                Some(response) if !response.bytes().is_empty() => {
                    store_day(day, response.bytes()).await?;
                }
                None => {
                    let now = laravel::now().timestamp();
                    db::query!(
                        "WITH missing AS (INSERT INTO crates_io.missing_download_days (date)
                         VALUES ({day}) ON CONFLICT DO NOTHING)
                         INSERT INTO crates_io.sync_state (name,through_at,finished_at) VALUES ('download-archive', {day}::date::timestamp AT TIME ZONE 'UTC', {now})
                         ON CONFLICT (name) DO UPDATE SET through_at=excluded.through_at, finished_at=excluded.finished_at"
                    )
                    .statement()
                    .await?;
                }
                Some(_) => return Err(Error::msg(format!("Empty crates.io archive for {day}"))),
            }
        }
        Ok(())
    }
}

async fn store_day(day: Date, bytes: &[u8]) -> Result<()> {
    let mut csv = csv::Reader::from_reader(bytes);
    if csv
        .headers()
        .map_err(csv_error)?
        .iter()
        .ne(["version_id", "downloads"])
    {
        return Err(Error::msg("Unexpected crates.io download archive columns"));
    }
    db::transaction(async |_| {
        let mut batch = Vec::with_capacity(2_000);
        for row in csv.deserialize() {
            batch.push(row.map_err(csv_error)?);
            if batch.len() == batch.capacity() {
                store_batch(day, &batch).await?;
                batch.clear();
            }
        }
        store_batch(day, &batch).await?;
        let now = laravel::now().timestamp();
        db::query!(
            "INSERT INTO crates_io.sync_state (name,through_at,finished_at) VALUES ('download-archive', {day}::date::timestamp AT TIME ZONE 'UTC', {now})
             ON CONFLICT (name) DO UPDATE SET through_at=excluded.through_at, finished_at=excluded.finished_at"
        ).statement().await?;
        Ok(())
    }).await
}

async fn store_batch(day: Date, batch: &[DayRow]) -> Result<()> {
    let content = serde_json::to_value(batch).map_err(|error| Error::msg(error.to_string()))?;
    db::query!(
        "INSERT INTO crates_io.version_downloads (version_id, date, downloads)
         SELECT version_id, {day}::date, downloads
         FROM jsonb_to_recordset({content}::jsonb) r(version_id integer, downloads integer)
         ON CONFLICT (version_id,date) DO UPDATE SET downloads=excluded.downloads"
    )
    .statement()
    .await?;
    Ok(())
}

fn csv_error(error: csv::Error) -> Error {
    Error::msg(format!("Invalid crates.io download archive: {error}"))
}
