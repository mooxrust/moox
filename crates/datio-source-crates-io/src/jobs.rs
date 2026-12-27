use std::time::{Duration, Instant};

use futures_util::{StreamExt, stream};
use laravel::console::command;
use laravel::queue::{self, Job, Queueable, job};
use laravel::time::{Timestamp, ToSpan, ZonedDateTimeArithmetic, civil};
use laravel::{Error, Result, cache, db};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{api::Api, archives::RefreshDownloadArchive, refresh};

const RECENT: &str = "/crates?sort=recent-updates&per_page=100";
const CHANGES_BUDGET: Duration = Duration::from_secs(600);
const CRATES_BUDGET: Duration = Duration::from_secs(210);
const VERSIONS_BUDGET: Duration = Duration::from_secs(180);
const VERSION_BATCH: i64 = 64;
const VERSION_CONCURRENCY: usize = 8;

/// Queue one crates.io update cycle after importing the initial dump.
#[command("crates-io:sync")]
pub async fn sync() -> Result<()> {
    if Api::after_bootstrap().await?.is_none() {
        return Err(Error::msg(
            "Import the crates.io dump, enable the source and set CRATES_IO_USER_AGENT with a contact address",
        ));
    }
    DiscoverChanges.dispatch().await?;
    RefreshCrates.dispatch().await?;
    RefreshVersions.dispatch().await?;
    RefreshRegistry.dispatch().await?;
    RefreshDownloadArchive.dispatch().await?;
    Ok(())
}

pub(crate) async fn dispatch_locally() -> Result<()> {
    let snapshot: Option<Timestamp> = db::query!("SELECT snapshot_at FROM crates_io.dump_import")
        .scalar()
        .await?;
    let Some(snapshot) = snapshot else {
        return dispatch_due(
            "crates-io:dispatch:dump",
            24.hours(),
            crate::dump::ImportDump,
        )
        .await;
    };
    if let Some(day) = dump_due(snapshot)? {
        dispatch_due(
            &format!("crates-io:dispatch:dump:{day}"),
            24.hours(),
            crate::dump::ImportDump,
        )
        .await?;
    }

    dispatch_due("crates-io:dispatch:discovery", 5.minutes(), DiscoverChanges).await?;
    dispatch_due("crates-io:dispatch:crates", 1.minutes(), RefreshCrates).await?;
    dispatch_due("crates-io:dispatch:versions", 1.minutes(), RefreshVersions).await?;
    dispatch_due("crates-io:dispatch:registry", 1.hours(), RefreshRegistry).await?;
    dispatch_due(
        "crates-io:dispatch:archive",
        1.hours(),
        RefreshDownloadArchive,
    )
    .await?;
    dispatch_due(
        "crates-io:dispatch:repositories",
        1.minutes(),
        HarvestRepositories,
    )
    .await?;
    Ok(())
}

#[derive(db::FromRow)]
struct HarvestRow {
    id: i32,
    repository: String,
}

#[derive(Queueable)]
pub struct HarvestRepositories;

#[job(queue = "crates-io", unique_for = 5.minutes(), tries = 3, backoff = 30.seconds(), timeout = 2.minutes())]
impl HarvestRepositories {
    pub async fn handle(self) -> Result<()> {
        if Api::after_bootstrap().await?.is_none() {
            return Ok(());
        }
        harvest_batch().await?;
        Ok(())
    }
}

pub(crate) async fn harvest_batch() -> Result<bool> {
    let after = db::query!("SELECT last_id FROM crates_io.sync_state WHERE name = 'repositories'")
        .scalar::<Option<i32>>()
        .await?
        .flatten()
        .unwrap_or(0);
    let rows: Vec<HarvestRow> = db::query!(
        "SELECT id, repository FROM crates_io.crates
         WHERE id > {after} AND removed_at IS NULL AND repository IS NOT NULL
         ORDER BY id LIMIT 500"
    )
    .select_as()
    .await?;
    let mut last = after;
    for row in rows {
        datio_source_repositories::report(&row.repository, "crates-io").await?;
        last = row.id;
    }
    if last != after {
        db::query!(
            "INSERT INTO crates_io.sync_state (name, last_id) VALUES ('repositories', {last})
             ON CONFLICT (name) DO UPDATE SET last_id = excluded.last_id"
        )
        .statement()
        .await?;
        return Ok(true);
    }
    Ok(false)
}

pub(crate) async fn harvest_all() -> Result<()> {
    while harvest_batch().await? {}
    Ok(())
}

/// The UTC day whose dump is due: after the import hour, while the stored
/// snapshot predates that day.
fn dump_due(snapshot: Timestamp) -> Result<Option<civil::Date>> {
    // laravel::now() is in UTC, the time zone crates.io publishes in.
    let now = laravel::now();
    let midnight = now
        .start_of_day()
        .map_err(|error| Error::msg(error.to_string()))?;
    Ok(
        (now.hour() >= crate::dump::IMPORT_HOUR_UTC && snapshot < midnight.timestamp())
            .then(|| now.date()),
    )
}

async fn dispatch_due(
    key: &str,
    interval: impl Into<ZonedDateTimeArithmetic>,
    job: impl Job,
) -> Result<()> {
    if cache::add(key, true, interval).await?
        && let Err(error) = queue::dispatch(job).await
    {
        cache::forget(key).await?;
        return Err(error);
    }
    Ok(())
}

#[derive(Queueable)]
pub struct DiscoverChanges;

#[derive(Debug, db::FromRow)]
struct Scan {
    through_at: Timestamp,
    scan_head: Option<Timestamp>,
    next_page: Option<String>,
    snapshot: Timestamp,
}

#[derive(Deserialize)]
struct RecentCrates {
    crates: Vec<ChangedCrate>,
    meta: Page,
}

#[derive(Deserialize)]
struct ChangedCrate {
    name: String,
    updated_at: String,
}

#[derive(Deserialize)]
struct Page {
    next_page: Option<String>,
}

#[job(queue = "crates-io", unique_for = 15.minutes(), tries = 3, backoff = 1.minutes(), timeout = 15.minutes())]
impl DiscoverChanges {
    pub async fn handle(self) -> Result<()> {
        let Some(api) = Api::after_bootstrap().await? else {
            return Ok(());
        };
        let index = if laravel::config().app.env != laravel::config::app::Environment::Testing {
            record_index_changes().await
        } else {
            Ok(())
        };
        let recent = scan_recent_changes(&api).await;
        index?;
        recent?;
        Ok(())
    }
}

async fn scan_recent_changes(api: &Api) -> Result<()> {
    let mut scan: Scan = db::query!(
        "SELECT coalesce(s.through_at, d.snapshot_at) AS through_at, s.scan_head, s.next_page,
                d.snapshot_at AS snapshot
             FROM crates_io.dump_import d LEFT JOIN crates_io.sync_state s ON s.name = 'changes'"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| Error::msg("Missing crates.io snapshot"))?;
    let cutoff = scan.through_at.as_second() - 600;
    let started = Instant::now();

    loop {
        if started.elapsed() >= CHANGES_BUDGET {
            break;
        }
        let path = scan
            .next_page
            .as_ref()
            .map_or_else(|| RECENT.to_owned(), |next| format!("/crates{next}"));
        let response: RecentCrates = api.get(&path).await?;
        let mut observed = Vec::new();
        let mut reached_cutoff = false;
        for entry in &response.crates {
            let updated_at: Timestamp = entry.updated_at.parse().map_err(|error| {
                Error::msg(format!("Invalid crates.io update timestamp: {error}"))
            })?;
            if updated_at.as_second() < cutoff {
                reached_cutoff = true;
                break;
            }
            scan.scan_head = Some(
                scan.scan_head
                    .map_or(updated_at, |head| head.max(updated_at)),
            );
            observed.push(json!({"name": entry.name, "requested_at": entry.updated_at}));
        }
        let next = if reached_cutoff {
            None
        } else {
            response
                .meta
                .next_page
                .map(|page| {
                    if page.starts_with("?") {
                        Ok(page)
                    } else {
                        Err(Error::msg("Invalid crates.io pagination link"))
                    }
                })
                .transpose()?
        };
        if next.is_some() && (next == scan.next_page || response.crates.is_empty()) {
            return Err(Error::msg("crates.io returned a non-advancing page"));
        }
        scan.next_page = next;
        let completed = scan.next_page.is_none();
        if completed {
            scan.through_at = scan
                .through_at
                .max(scan.scan_head.take().unwrap_or(scan.through_at));
        }
        let persisted = save_page(&scan, Value::Array(observed), completed).await?;
        if completed || !persisted {
            break;
        }
    }
    Ok(())
}

/// Persist one scanned page. Returns `false` without writing when a dump import
/// committed a newer snapshot since this scan began: its cutover resets the
/// `changes` cursor and clears `pending_crates`, so writing this page's cursor
/// back would resurrect a stale position and strand the changes since the new
/// snapshot. The next scan restarts from the new snapshot. Mirrors the guard in
/// `record_index_changes`.
async fn save_page(scan: &Scan, observed: Value, completed: bool) -> Result<bool> {
    db::transaction(async |_| {
        let current: Option<Timestamp> =
            db::query!("SELECT snapshot_at FROM crates_io.dump_import FOR SHARE")
                .scalar()
                .await?;
        if current != Some(scan.snapshot) {
            return Ok(false);
        }
        db::query!(
            "INSERT INTO crates_io.pending_crates (name, requested_at)
             SELECT name, requested_at FROM jsonb_to_recordset({observed}::jsonb) AS changes(name text, requested_at timestamptz)
             ON CONFLICT (name) DO UPDATE SET requested_at = excluded.requested_at
             WHERE pending_crates.requested_at < excluded.requested_at"
        ).statement().await?;
        let finished_at = completed.then(|| laravel::now().timestamp());
        let Scan { through_at, scan_head, next_page, .. } = scan;
        db::query!(
            "INSERT INTO crates_io.sync_state (name, through_at, scan_head, next_page, finished_at)
             VALUES ('changes', {through_at}, {scan_head}, {next_page}, {finished_at})
             ON CONFLICT (name) DO UPDATE SET through_at = excluded.through_at, scan_head = excluded.scan_head,
               next_page = excluded.next_page, finished_at = coalesce(excluded.finished_at, sync_state.finished_at)"
        ).statement().await?;
        Ok(true)
    }).await
}

#[derive(Queueable)]
pub struct RefreshCrates;

#[derive(db::FromRow)]
struct PendingCrate {
    name: String,
    requested_at: Timestamp,
}

#[job(queue = "crates-io", unique_for = 15.minutes(), tries = 3, backoff = 1.minutes(), timeout = 6.minutes())]
impl RefreshCrates {
    pub async fn handle(self) -> Result<()> {
        let Some(api) = Api::after_bootstrap().await? else {
            return Ok(());
        };
        let pending: Vec<PendingCrate> = db::query!(
            "SELECT name, requested_at FROM crates_io.pending_crates
             WHERE processed_at IS NULL OR processed_at < requested_at ORDER BY requested_at,name"
        )
        .select_as()
        .await?;
        let started = Instant::now();
        let mut failure = None;
        for PendingCrate { name, requested_at } in &pending {
            if started.elapsed() >= CRATES_BUDGET {
                break;
            }
            match refresh::krate(&api, name).await {
                Ok(()) => {
                    db::query!("UPDATE crates_io.pending_crates SET processed_at = {requested_at} WHERE name = {name}")
                        .statement()
                        .await?;
                }
                Err(error) => {
                    if failure.is_none() {
                        failure = Some(error);
                    }
                }
            }
        }
        if let Some(error) = failure {
            return Err(error);
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct RefreshVersions;

#[job(queue = "crates-io", unique_for = 15.minutes(), tries = 3, backoff = 1.minutes(), timeout = 4.minutes())]
impl RefreshVersions {
    pub async fn handle(self) -> Result<()> {
        let Some(api) = Api::after_bootstrap().await? else {
            return Ok(());
        };
        let client = api.client();
        let started = Instant::now();
        let mut failure = None;
        let mut after: Option<String> = None;
        loop {
            if started.elapsed() >= VERSIONS_BUDGET {
                break;
            }
            let pending: Vec<String> = match after.as_deref() {
                Some(after) => {
                    db::query!(
                        "SELECT DISTINCT c.name FROM crates_io.versions v
                     JOIN crates_io.crates c ON c.id=v.crate_id
                     WHERE v.pending_details AND c.removed_at IS NULL AND c.name > {after}
                     ORDER BY c.name LIMIT {VERSION_BATCH}"
                    )
                    .select_as()
                    .await?
                }
                None => {
                    db::query!(
                        "SELECT DISTINCT c.name FROM crates_io.versions v
                     JOIN crates_io.crates c ON c.id=v.crate_id
                     WHERE v.pending_details AND c.removed_at IS NULL
                     ORDER BY c.name LIMIT {VERSION_BATCH}"
                    )
                    .select_as()
                    .await?
                }
            };
            if pending.is_empty() {
                break;
            }
            let count = pending.len();
            let last = pending.last().cloned();
            let results: Vec<Result<bool>> = stream::iter(
                pending
                    .into_iter()
                    .map(|name| async move { crate::index::apply_sparse(client, &name).await }),
            )
            .buffer_unordered(VERSION_CONCURRENCY)
            .collect()
            .await;
            for result in results {
                if let Err(error) = result
                    && failure.is_none()
                {
                    failure = Some(error);
                }
            }
            after = last;
            if count < VERSION_BATCH as usize {
                break;
            }
        }
        if let Some(error) = failure {
            return Err(error);
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct RefreshRegistry;

#[job(queue = "crates-io", unique_for = 15.minutes(), tries = 3, backoff = 1.minutes(), timeout = 2.minutes())]
impl RefreshRegistry {
    pub async fn handle(self) -> Result<()> {
        let Some(api) = Api::after_bootstrap().await? else {
            return Ok(());
        };
        refresh::registry(&api).await?;
        mark_finished("registry", None).await
    }
}

async fn record_index_changes() -> Result<()> {
    let snapshot: Timestamp = db::query!("SELECT snapshot_at FROM crates_io.dump_import")
        .scalar()
        .await?
        .ok_or_else(|| Error::msg("Missing crates.io snapshot"))?;
    let cursor = db::query!("SELECT next_page FROM crates_io.sync_state WHERE name = 'index'")
        .scalar::<Option<String>>()
        .await?
        .flatten();
    let dir = crate::index::index_dir();
    let Some((head, crates)) = tokio::task::spawn_blocking(move || {
        crate::index::ensure_clone(&dir)?;
        crate::index::changed_crates(&dir, cursor.as_deref(), &snapshot.to_string())
    })
    .await
    .map_err(|error| Error::msg(error.to_string()))??
    else {
        return Ok(());
    };
    let now = laravel::now().timestamp();
    db::transaction(async |_| {
        let current: Option<Timestamp> = db::query!("SELECT snapshot_at FROM crates_io.dump_import FOR SHARE").scalar().await?;
        if current != Some(snapshot) {
            return Ok(());
        }
        let names = json!(crates);
        db::query!(
            "INSERT INTO crates_io.pending_crates (name, requested_at)
             SELECT value, {now} FROM jsonb_array_elements_text({names}::jsonb)
             ON CONFLICT (name) DO UPDATE SET requested_at = greatest(pending_crates.requested_at, excluded.requested_at)"
        ).statement().await?;
        db::query!(
            "INSERT INTO crates_io.sync_state (name, next_page, finished_at) VALUES ('index', {head}, {now})
             ON CONFLICT (name) DO UPDATE SET next_page = excluded.next_page, finished_at = excluded.finished_at"
        ).statement().await?;
        Ok(())
    }).await?;
    Ok(())
}

async fn mark_finished(name: &str, last_id: Option<i32>) -> Result<()> {
    let finished_at = laravel::now().timestamp();
    db::query!(
        "INSERT INTO crates_io.sync_state (name, last_id, finished_at) VALUES ({name}, {last_id}, {finished_at})
         ON CONFLICT (name) DO UPDATE SET last_id = excluded.last_id, finished_at = excluded.finished_at"
    )
    .statement()
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Scan, save_page};
    use crate::dump::ImportDump;
    use laravel::testing::prelude::*;
    use laravel::time::Timestamp;
    use laravel::{db, queue};
    use serde_json::json;

    fn at(time: &str) -> Timestamp {
        time.parse().unwrap()
    }

    async fn set_snapshot(snapshot: &str) -> laravel::Result<()> {
        let metadata = json!({ "timestamp": snapshot });
        db::query!(
            "INSERT INTO crates_io.dump_import (snapshot_at, imported_at, metadata)
             VALUES ({snapshot}::timestamptz, now(), {metadata})
             ON CONFLICT (singleton) DO UPDATE SET snapshot_at = excluded.snapshot_at"
        )
        .statement()
        .await?;
        Ok(())
    }

    // crates.io publishes the dump shortly after 02:00 UTC. The local worker must
    // wait for 03:00 UTC, import once per day, and skip a day whose dump it
    // already has, so it never imports the previous day's dump.
    #[laravel::test(app = create)]
    async fn the_dump_is_imported_once_after_its_daily_publication(
        app: Application,
    ) -> laravel::Result<()> {
        let queue = queue::fake();
        set_snapshot("2026-03-09T02:00:12Z").await?;

        app.travel_to(at("2026-03-10T02:59:00Z"));
        app.tick("crates-io:dispatch").await?;
        queue.assert_not_pushed::<ImportDump>();

        app.travel_to(at("2026-03-10T03:00:00Z"));
        app.tick("crates-io:dispatch").await?;
        app.travel_to(at("2026-03-10T05:00:00Z"));
        app.tick("crates-io:dispatch").await?;
        queue.assert_pushed_times::<ImportDump>(1);

        set_snapshot("2026-03-11T02:00:12Z").await?;
        app.travel_to(at("2026-03-11T04:00:00Z"));
        app.tick("crates-io:dispatch").await?;
        queue.assert_pushed_times::<ImportDump>(1);
        Ok(())
    }

    fn create() -> Application {
        let url = std::env::var("CRATES_IO_TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres@127.0.0.1/datio_worker".into());
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(datio_source_repositories::RepositoriesProvider);
                providers.add(crate::CratesIoProvider);
            })
            .with_envs([
                ("CRATES_IO_ENABLED", "true"),
                (
                    "CRATES_IO_USER_AGENT",
                    "Datio test (mailto:fixtures@datio.local)",
                ),
                ("QUEUE_CONNECTION", "sync"),
                ("SESSION_DRIVER", "memory"),
                ("CACHE_STORE", "memory"),
                ("DB_CONNECTION", "postgres"),
                ("DATABASE_URL", url.as_str()),
            ])
            .with_config(|config, _| {
                let db = &mut config.database;
                if let Some(connection) = db.connections.get_mut(&db.default) {
                    *connection = connection
                        .clone()
                        .initialize("SET search_path TO public,crates_io");
                }
            })
            .refresh_database()
            .create()
    }

    fn scan_at(snapshot: &str) -> Scan {
        let snapshot: Timestamp = snapshot.parse().unwrap();
        Scan {
            through_at: snapshot,
            scan_head: None,
            next_page: None,
            snapshot,
        }
    }

    // A changes scan captures the dump snapshot when it starts. Because the
    // import no longer blocks the scan, a dump cutover can commit a newer
    // snapshot before the scan saves its page: it resets the `changes` cursor
    // and empties `pending_crates`. `save_page` must then discard the page
    // instead of resurrecting the old cursor and re-queuing into the emptied
    // table, which would strand every change since the new snapshot.
    #[laravel::test(app = create)]
    async fn save_page_discards_a_page_captured_before_a_cutover(
        app: Application,
    ) -> laravel::Result<()> {
        let start = "2026-01-01T00:00:00Z";
        let metadata = json!({ "timestamp": start });
        db::query!(
            "INSERT INTO crates_io.dump_import (snapshot_at, imported_at, metadata)
             VALUES ({start}::timestamptz, now(), {metadata})"
        )
        .statement()
        .await?;
        let observed = json!([{ "name": "raced", "requested_at": "2026-01-03T00:00:00Z" }]);
        let scan = scan_at(start);

        // Snapshot unchanged since the scan began: the page is persisted.
        assert!(save_page(&scan, observed.clone(), true).await?);
        app.assert_database_has("crates_io.pending_crates", json!({ "name": "raced" }))
            .await;

        // A cutover bumps the snapshot, resets the feed cursor and empties the
        // pending table, exactly as publish_dump.sql does.
        let after = "2026-06-01T00:00:00Z";
        db::query!("UPDATE crates_io.dump_import SET snapshot_at = {after}::timestamptz")
            .statement()
            .await?;
        db::query!("DELETE FROM crates_io.sync_state WHERE name = 'changes'")
            .statement()
            .await?;
        db::query!("TRUNCATE crates_io.pending_crates")
            .statement()
            .await?;

        // The same scan, captured before the cutover, must now be discarded.
        assert!(!save_page(&scan, observed, true).await?);
        app.assert_database_count("crates_io.pending_crates", 0)
            .await;
        assert_eq!(
            db::query!("SELECT name FROM crates_io.sync_state WHERE name = 'changes'")
                .scalar::<String>()
                .await?,
            None,
            "the reset changes cursor must not be restored"
        );
        Ok(())
    }
}
