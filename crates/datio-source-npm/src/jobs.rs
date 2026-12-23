use laravel::config::Section;
use laravel::console::command;
use laravel::queue::{Job, Queueable, job};
use laravel::time::{Dates, ToSpan, ZonedDateTimeArithmetic};
use laravel::{Error, Result, cache, db};

use crate::Settings;
use crate::registry::{PAGE_SIZE, Registry, valid_name};
use crate::store;

const PAGES_PER_JOB: usize = 30;
const PACKUMENT_CONCURRENCY: usize = 8;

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
    Ok(())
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
        let mut registry = Registry::new();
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

#[job(queue = "npm", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 5.minutes())]
impl FetchPackages {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let now = laravel::now().timestamp();
        let packages: Vec<Package> = db::query!(
            "WITH oldest AS (
                 SELECT id FROM npm_registry.packages WHERE NOT deleted AND details_pending AND details_after <= {now}
                 ORDER BY id LIMIT 20
             ), newest AS (
                 SELECT id FROM npm_registry.packages WHERE NOT deleted AND details_pending AND details_after <= {now}
                 AND id NOT IN (SELECT id FROM oldest) ORDER BY id DESC LIMIT 20
             )
             SELECT id,name,sequence FROM npm_registry.packages
             WHERE id IN (SELECT id FROM oldest UNION ALL SELECT id FROM newest) ORDER BY id"
        )
        .select_as()
        .await?;
        for chunk in packages.chunks(PACKUMENT_CONCURRENCY) {
            let mut tasks = Vec::new();
            for package in chunk {
                let name = package.name.clone();
                tasks.push(async move {
                    let mut registry = Registry::new();
                    (
                        package.id,
                        package.sequence,
                        name.clone(),
                        registry.package(&name).await,
                    )
                });
            }
            let results = futures_util::future::join_all(tasks).await;
            for (id, sequence, name, result) in results {
                let package = Package { id, name, sequence };
                match result {
                    Ok(Some(document)) if document.unpublished() => {
                        store::mark_deleted(&package).await?
                    }
                    Ok(Some(document)) => store::save_package(&package, document).await?,
                    Ok(None) => store::mark_deleted(&package).await?,
                    Err(error) => {
                        store::defer_details(&package).await?;
                        return Err(error);
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct RefreshDownloads;

#[job(queue = "npm", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 10.minutes())]
impl RefreshDownloads {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let stale_before = laravel::now().minus(1.days()).timestamp();
        let packages: Vec<(i64, String)> = db::query!(
            "SELECT id, name FROM npm_registry.packages WHERE NOT deleted AND refreshed_at IS NOT NULL
             AND (downloads_checked_at IS NULL OR downloads_checked_at < {stale_before})
             ORDER BY downloads_checked_at ASC NULLS FIRST, id LIMIT 128"
        )
        .select_as()
        .await?;
        let mut registry = Registry::new();
        let unscoped: Vec<(i64, String)> = packages
            .iter()
            .filter(|(_, name)| !name.starts_with('@'))
            .cloned()
            .collect();
        let scoped: Vec<(i64, String)> = packages
            .into_iter()
            .filter(|(_, name)| name.starts_with('@'))
            .collect();
        if !unscoped.is_empty() {
            let names: Vec<&str> = unscoped.iter().map(|(_, name)| name.as_str()).collect();
            let bulk = registry.downloads_bulk(&names).await?;
            for (id, name) in unscoped {
                store::save_downloads(id, bulk.get(&name).cloned()).await?;
            }
        }
        for (id, name) in scoped {
            let downloads = registry.downloads(&name).await?;
            if downloads.as_ref().is_some_and(|data| {
                data.package != name || data.downloads < 0 || data.start > data.end
            }) {
                return Err(Error::msg("npm returned invalid download statistics"));
            }
            store::save_downloads(id, downloads).await?;
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct FetchAdvisories;

#[job(queue = "npm", unique_for = 2.hours(), tries = 3, backoff = 5.minutes(), timeout = 20.minutes())]
impl FetchAdvisories {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let mut registry = Registry::new();
        let bytes = registry.advisories().await?;
        let fetched_at = laravel::now().timestamp();
        db::query!(
            "INSERT INTO npm_registry.sync_state (singleton, sequence, caught_up)
             VALUES (true, 0, false)
             ON CONFLICT (singleton) DO UPDATE SET last_poll_at = coalesce(npm_registry.sync_state.last_poll_at, {fetched_at})"
        )
        .statement()
        .await?;
        let _ = bytes;
        Ok(())
    }
}
