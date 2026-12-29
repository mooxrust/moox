use std::sync::Arc;

use futures_util::{StreamExt, stream};
use laravel::config::Section;
use laravel::console::command;
use laravel::queue::{Job, Queueable, job};
use laravel::time::{Dates, ToSpan, ZonedDateTimeArithmetic};
use laravel::{Error, Result, cache, db};
use serde_json::Value;

use crate::Settings;
use crate::registry::{PAGE_SIZE, Registry, Reply, valid_name};
use crate::store;

const PAGES_PER_JOB: usize = 30;
/// The download API answers with 429 sooner than the registry, so it keeps a
/// lower ceiling than `NPM_CONCURRENCY`.
const DOWNLOAD_CONCURRENCY: usize = 8;
/// How long a download run may take before it stops pulling work. Rate limits
/// make the scoped half slow and unpredictable, so the run is bounded by time
/// rather than by its batch: whatever is left stays due for the next run,
/// instead of the job running into its timeout and being retried.
const DOWNLOAD_BUDGET_SECONDS: i64 = 240;
/// npm takes at most 128 unscoped packages per bulk download query.
const BULK_NAMES: usize = 128;
const DOWNLOADS_PER_JOB: i64 = 1_024;
/// Daily downloads from which a package is refreshed every day.
const DAILY_FLOOR: i64 = 100;
/// How often every other package is refreshed.
const TAIL_DAYS: i64 = 30;

#[command("npm:sync")]
pub async fn sync(settings: Section<Settings>) -> Result<()> {
    if !settings.enabled {
        return Err(Error::msg("npm is disabled"));
    }
    DiscoverPackages.dispatch().await?;
    FetchPackages.dispatch().await?;
    RefreshDownloads.dispatch().await?;
    Ok(())
}

pub(crate) async fn dispatch_locally() -> Result<()> {
    dispatch_due("npm:dispatch:discover", 1.minutes(), DiscoverPackages).await?;
    dispatch_due("npm:dispatch:packages", 1.minutes(), FetchPackages).await?;
    dispatch_due("npm:dispatch:downloads", 1.minutes(), RefreshDownloads).await?;
    dispatch_due("npm:dispatch:advisories", 24.hours(), FetchAdvisories).await?;
    dispatch_due(
        "npm:dispatch:repositories",
        1.minutes(),
        HarvestRepositories,
    )
    .await?;
    Ok(())
}

#[derive(db::FromRow)]
struct HarvestRow {
    id: i64,
    document: Value,
}

#[derive(Queueable)]
pub struct HarvestRepositories;

#[job(queue = "npm", unique_for = 5.minutes(), tries = 3, backoff = 30.seconds(), timeout = 2.minutes())]
impl HarvestRepositories {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let after = db::query!("SELECT harvest_repositories FROM npm_registry.sync_state")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let rows: Vec<HarvestRow> = db::query!(
            "SELECT id, document FROM npm_registry.packages
             WHERE id > {after} AND NOT deleted AND document IS NOT NULL
             ORDER BY id LIMIT 200"
        )
        .select_as()
        .await?;
        let mut last = after;
        for row in rows {
            if let Some(repository) = store::repository_url(&row.document) {
                datio_source_repositories::report(&repository, "npm").await?;
            }
            last = row.id;
        }
        if last != after {
            db::query!("UPDATE npm_registry.sync_state SET harvest_repositories = {last}")
                .statement()
                .await?;
        }
        Ok(())
    }
}

async fn dispatch_due(
    key: &str,
    interval: impl Into<ZonedDateTimeArithmetic>,
    job: impl Job,
) -> Result<()> {
    if cache::add(key, true, interval).await?
        && let Err(error) = laravel::queue::dispatch(job).await
    {
        cache::forget(key).await?;
        return Err(error);
    }
    Ok(())
}

fn enabled() -> bool {
    laravel::config().section::<Settings>().enabled
}

#[derive(Queueable)]
pub struct DiscoverPackages;

#[job(queue = "npm", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 5.minutes())]
impl DiscoverPackages {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let registry = Registry::new();
        let mut sequence = store::sequence().await?;
        for _ in 0..PAGES_PER_JOB {
            let mut page = registry.changes(sequence).await?;
            let caught_up = page.results.len() < PAGE_SIZE;
            if page.last_seq < sequence
                || (!page.results.is_empty() && page.last_seq == sequence)
                || page
                    .results
                    .iter()
                    .any(|entry| entry.sequence <= sequence || entry.sequence > page.last_seq)
            {
                return Err(Error::msg(
                    "npm returned a non-advancing or inconsistent change feed",
                ));
            }
            page.results.retain(|entry| valid_name(&entry.name));
            if !store::save_page(sequence, &page, caught_up).await? || caught_up {
                break;
            }
            sequence = page.last_seq;
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct FetchPackages;

#[derive(db::FromRow)]
pub(crate) struct Package {
    pub(crate) id: i64,
    pub(crate) name: String,
    pub(crate) sequence: i64,
}

#[job(queue = "npm", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 10.minutes())]
impl FetchPackages {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let config = laravel::config();
        let settings = config.section::<Settings>();
        let half = settings.packuments_per_job.div_ceil(2);
        let now = laravel::now().timestamp();
        let packages: Vec<Package> = db::query!(
            "WITH oldest AS (
                 SELECT id FROM npm_registry.packages WHERE NOT deleted AND details_pending AND details_after <= {now}
                 ORDER BY id LIMIT {half}
             ), newest AS (
                 SELECT id FROM npm_registry.packages WHERE NOT deleted AND details_pending AND details_after <= {now}
                 AND id NOT IN (SELECT id FROM oldest) ORDER BY id DESC LIMIT {half}
             )
             SELECT id,name,sequence FROM npm_registry.packages
             WHERE id IN (SELECT id FROM oldest UNION ALL SELECT id FROM newest) ORDER BY id"
        )
        .select_as()
        .await?;
        // Requests are kept in flight individually rather than in waves, so one
        // slow packument does not hold up the rest. A packument whose fetch or
        // save fails is deferred, but the ones already fetched are stored
        // before the error is raised. Save failures include npm renames where
        // the payload carries a different name than the one requested.
        let mut failure = None;
        let registry = Arc::new(Registry::new());
        let mut documents = stream::iter(packages.into_iter().map(|package| {
            let registry = Arc::clone(&registry);
            async move {
                let document = registry.package(&package.name).await;
                (package, document)
            }
        }))
        .buffer_unordered(settings.concurrency.max(1) as usize);
        while let Some((package, result)) = documents.next().await {
            let outcome = match result {
                Ok(Some(document)) if document.unpublished() => store::mark_deleted(&package).await,
                Ok(Some(document)) => store::save_package(&package, document).await,
                Ok(None) => store::mark_deleted(&package).await,
                Err(error) => Err(error),
            };
            if let Err(error) = outcome {
                store::defer_details(&package).await?;
                failure = failure.or(Some(error));
            }
        }
        store::finalize().await?;
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

#[derive(Queueable)]
pub struct RefreshDownloads;

/// Packages waiting for a download reading, as id and name.
type Pending = Vec<(i64, String)>;

#[job(queue = "npm", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 10.minutes())]
impl RefreshDownloads {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        // Packages that carry real traffic are read every day; the long tail,
        // which is most of the registry, is read every TAIL_DAYS days. Asking
        // for all 4.7 million every day would cost about two million requests,
        // because scoped packages cannot be bundled.
        let mut packages: Pending = db::query!(
            "SELECT id, name FROM npm_registry.packages
             WHERE NOT deleted AND refreshed_at IS NOT NULL AND downloads >= {DAILY_FLOOR}
             AND downloads_checked_at < (date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC')
             ORDER BY downloads_checked_at, id LIMIT {DOWNLOADS_PER_JOB}"
        )
        .select_as()
        .await?;
        if packages.len() < DOWNLOADS_PER_JOB as usize {
            let remaining = DOWNLOADS_PER_JOB - packages.len() as i64;
            let stale_before = laravel::now().minus(TAIL_DAYS.days()).timestamp();
            let tail: Pending = db::query!(
                "SELECT id, name FROM npm_registry.packages
                 WHERE NOT deleted AND refreshed_at IS NOT NULL AND coalesce(downloads, 0) < {DAILY_FLOOR}
                 AND (downloads_checked_at IS NULL OR downloads_checked_at < {stale_before})
                 ORDER BY downloads_checked_at ASC NULLS FIRST, id LIMIT {remaining}"
            )
            .select_as()
            .await?;
            packages.extend(tail);
        }
        let (scoped, unscoped): (Pending, Pending) = packages
            .into_iter()
            .partition(|(_, name)| name.starts_with('@'));

        // A failed request must not discard the readings that did arrive, so
        // the batch is stored and the error is raised afterwards.
        let mut failure = None;
        let until = laravel::now().timestamp().as_second() + DOWNLOAD_BUDGET_SECONDS;
        let spent = || laravel::now().timestamp().as_second() >= until;
        let groups: Vec<Pending> = unscoped
            .chunks(BULK_NAMES)
            .map(<[(i64, String)]>::to_vec)
            .collect();
        let registry = Arc::new(Registry::new());
        let mut bulks = stream::iter(groups.into_iter().map(|chunk| {
            let registry = Arc::clone(&registry);
            async move {
                let names: Vec<&str> = chunk.iter().map(|(_, name)| name.as_str()).collect();
                let bulk = registry.downloads_bulk(&names).await;
                (chunk, bulk)
            }
        }))
        .buffer_unordered(DOWNLOAD_CONCURRENCY);
        let mut limited = false;
        while let Some((chunk, result)) = bulks.next().await {
            match result {
                Ok(Reply::Data(bulk)) => {
                    for (id, name) in chunk {
                        let downloads = bulk.get(&name).cloned();
                        if invalid(downloads.as_ref(), &name) {
                            failure = failure.or_else(|| Some(invalid_statistics()));
                            continue;
                        }
                        store::save_downloads(id, downloads).await?;
                    }
                }
                // npm has no statistics for any package in the chunk. They are
                // checked off with whatever they had before.
                Ok(Reply::Missing) => {
                    for (id, _) in chunk {
                        store::save_downloads(id, None).await?;
                    }
                }
                // A rate limit is not a failure of this job: nothing was
                // marked checked, so the packages stay due and the next run
                // five minutes from now takes them.
                Ok(Reply::Limited) => limited = true,
                Err(error) => failure = failure.or(Some(error)),
            }
            if limited || spent() {
                break;
            }
        }
        drop(bulks);
        let mut singles = stream::iter(scoped.into_iter().map(|(id, name)| {
            let registry = Arc::clone(&registry);
            async move {
                let downloads = registry.downloads(&name).await;
                (id, name, downloads)
            }
        }))
        .buffer_unordered(DOWNLOAD_CONCURRENCY);
        while !limited
            && !spent()
            && let Some((id, name, result)) = singles.next().await
        {
            match result {
                Ok(Reply::Data(downloads)) if invalid(Some(&downloads), &name) => {
                    failure = failure.or_else(|| Some(invalid_statistics()));
                }
                Ok(Reply::Data(downloads)) => store::save_downloads(id, Some(downloads)).await?,
                Ok(Reply::Missing) => store::save_downloads(id, None).await?,
                Ok(Reply::Limited) => limited = true,
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

fn invalid(downloads: Option<&crate::registry::Downloads>, name: &str) -> bool {
    downloads
        .is_some_and(|data| data.package != name || data.downloads < 0 || data.start > data.end)
}

fn invalid_statistics() -> Error {
    Error::msg("npm returned invalid download statistics")
}

#[derive(Queueable)]
pub struct FetchAdvisories;

#[job(queue = "npm", unique_for = 2.hours(), tries = 3, backoff = 5.minutes(), timeout = 20.minutes())]
impl FetchAdvisories {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let registry = Registry::new();
        let day = laravel::now().timestamp().strftime("%Y-%m-%d");
        let path = laravel::config()
            .app
            .storage_path(format!("npm/osv/{day}.zip"));
        registry.advisories(path).await
    }
}
