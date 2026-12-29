use std::sync::Arc;

use futures_util::{StreamExt, stream};
use gomod_parser::GoMod;
use laravel::config::Section;
use laravel::console::command;
use laravel::queue::{Queueable, job};
use laravel::time::{Timestamp, ToSpan};
use laravel::{Error, Result, cache, db};
use serde_json::{Value, json};

use crate::Settings;
use crate::proxy::{IndexEntry, PAGE_SIZE, Registry};

const PAGES_PER_JOB: usize = 30;

#[command("go:sync")]
pub async fn sync(settings: Section<Settings>) -> Result<()> {
    if !settings.enabled {
        return Err(Error::msg("Go is disabled"));
    }
    queue_updates().await
}

pub(crate) async fn dispatch_locally() -> Result<()> {
    const KEY: &str = "go:dispatch";
    if cache::add(KEY, true, 1.minutes()).await?
        && let Err(error) = queue_updates().await
    {
        cache::forget(KEY).await?;
        return Err(error);
    }
    Ok(())
}

async fn queue_updates() -> Result<()> {
    DiscoverModules.dispatch().await?;
    FetchModuleDetails.dispatch().await?;
    FetchManifests.dispatch().await?;
    FetchVulnerabilities.dispatch().await?;
    HarvestRepositories.dispatch().await?;
    Ok(())
}

fn origin_url(info: &Value) -> Option<String> {
    info.get("Origin")
        .and_then(|origin| origin.get("URL"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
}

#[derive(db::FromRow)]
struct HarvestRow {
    id: i64,
    path: String,
    info: Option<Value>,
}

#[derive(Queueable)]
pub struct HarvestRepositories;

#[job(queue = "go", unique_for = 5.minutes(), tries = 3, backoff = 30.seconds(), timeout = 2.minutes())]
impl HarvestRepositories {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let after = db::query!("SELECT harvest_repositories FROM go_registry.sync_state")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let rows: Vec<HarvestRow> = db::query!(
            "SELECT m.id, m.path, v.info
             FROM go_registry.modules m
             LEFT JOIN LATERAL (
                 SELECT info FROM go_registry.versions
                 WHERE module_id = m.id ORDER BY id DESC LIMIT 1
             ) v ON true
             WHERE m.id > {after}
             ORDER BY m.id LIMIT 500"
        )
        .select_as()
        .await?;
        let mut last = after;
        for row in rows {
            report_module(row.info.as_ref().and_then(origin_url), &row.path).await?;
            last = row.id;
        }
        if last != after {
            db::query!("UPDATE go_registry.sync_state SET harvest_repositories = {last}")
                .statement()
                .await?;
        }
        Ok(())
    }
}

async fn report_module(origin: Option<String>, path: &str) -> Result<()> {
    if let Some(url) = origin {
        datio_source_repositories::report(&url, "go").await?;
        return Ok(());
    }
    if let Some(parsed) = datio_source_repositories::parse_repository_url(path)
        && matches!(
            parsed.host.as_str(),
            "github.com" | "gitlab.com" | "bitbucket.org"
        )
    {
        datio_source_repositories::report(path, "go").await?;
    }
    Ok(())
}

fn enabled() -> bool {
    laravel::config().section::<Settings>().enabled
}

#[derive(Queueable)]
pub struct DiscoverModules;

#[job(queue = "go", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 5.minutes())]
impl DiscoverModules {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let registry = Registry::new();
        let mut cursor = cursor().await?;
        for _ in 0..PAGES_PER_JOB {
            let entries = registry.index(cursor.as_deref()).await?;
            let next = next_cursor(cursor.as_deref(), &entries)?;
            let caught_up = entries.len() < PAGE_SIZE;
            if !save_page(cursor, next.as_deref(), &entries, caught_up).await? || caught_up {
                break;
            }
            cursor = next;
        }
        Ok(())
    }
}

async fn cursor() -> Result<Option<String>> {
    Ok(db::query!("SELECT cursor FROM go_registry.sync_state")
        .scalar::<Option<String>>()
        .await?
        .flatten())
}

fn next_cursor(current: Option<&str>, entries: &[IndexEntry]) -> Result<Option<String>> {
    let mut previous = current
        .map(str::parse::<Timestamp>)
        .transpose()
        .map_err(timestamp_error)?;
    for entry in entries {
        let timestamp: Timestamp = entry.timestamp.parse().map_err(timestamp_error)?;
        if entry.path.is_empty()
            || entry.version.is_empty()
            || previous.is_some_and(|earlier| timestamp < earlier)
        {
            return Err(Error::msg(
                "Invalid or out-of-order entry in the Go index page",
            ));
        }
        previous = Some(timestamp);
    }
    let next = entries
        .last()
        .map(|entry| entry.timestamp.clone())
        .or_else(|| current.map(str::to_owned));
    if entries.len() >= PAGE_SIZE && next.as_deref() == current {
        return Err(Error::msg(
            "The Go index page did not advance past the last timestamp",
        ));
    }
    Ok(next)
}

fn timestamp_error(error: impl std::fmt::Display) -> Error {
    Error::msg(format!("Invalid Go index timestamp: {error}"))
}

async fn save_page(
    previous: Option<String>,
    next: Option<&str>,
    entries: &[IndexEntry],
    caught_up: bool,
) -> Result<bool> {
    let mut entries: Value = entries
        .iter()
        .map(|entry| {
            json!({
                "path": entry.path, "version": entry.version, "timestamp": entry.timestamp,
                "extra": (!entry.extra.is_empty()).then_some(&entry.extra),
            })
        })
        .collect();
    crate::nul::strip(&mut entries);
    let polled_at = laravel::now().timestamp();
    db::transaction(async |_| {
        let current = db::query!("SELECT cursor FROM go_registry.sync_state FOR UPDATE")
            .scalar::<Option<String>>()
            .await?
            .flatten();
        if current != previous {
            return Ok(false);
        }
        db::query!(
            "WITH entries AS (
                 SELECT path, version, timestamp, extra FROM jsonb_to_recordset({entries}::jsonb)
                     AS r(path text, version text, timestamp timestamptz, extra jsonb)
             ), new_modules AS (
                 INSERT INTO go_registry.modules (path)
                 SELECT DISTINCT path FROM entries ORDER BY path
                 ON CONFLICT (path) DO NOTHING RETURNING id, path
             ), modules AS (
                 SELECT id, path FROM new_modules
                 UNION ALL
                 SELECT id, path FROM go_registry.modules WHERE path IN (SELECT path FROM entries)
             ), new_versions AS (
                 INSERT INTO go_registry.versions (module_id, version, indexed_at, index_extra)
                 SELECT modules.id, entries.version, entries.timestamp, nullif(entries.extra, 'null'::jsonb)
                 FROM entries JOIN modules ON modules.path = entries.path
                 ORDER BY entries.timestamp, entries.path, entries.version
                 ON CONFLICT (module_id, version) DO NOTHING RETURNING id
             )
             UPDATE go_registry.sync_state SET cursor = {next}, caught_up = {caught_up},
                 last_index_poll_at = {polled_at}, modules = modules + (SELECT count(*) FROM new_modules),
                 versions = versions + (SELECT count(*) FROM new_versions)"
        )
        .statement()
        .await?;
        Ok(true)
    })
    .await
}

#[derive(Queueable)]
pub struct FetchManifests;

#[derive(db::FromRow)]
struct PendingVersion {
    id: i64,
    path: String,
    version: String,
}

#[job(queue = "go", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 10.minutes())]
impl FetchManifests {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let config = laravel::config();
        let settings = config.section::<Settings>();
        let limit = settings.versions_per_job;
        // Tagged versions come before pseudo-versions, which name single commits.
        // The filter and the order must match the index versions_queue exactly;
        // otherwise every run reads and sorts the whole table.
        let versions: Vec<PendingVersion> = db::query!(
            "SELECT v.id, m.path, v.version FROM go_registry.versions v
             JOIN go_registry.modules m ON m.id=v.module_id
             WHERE v.manifest_status='pending' OR v.info_checked_at IS NULL
             ORDER BY v.version ~ '[-.][0-9]{{14}}-[0-9a-f]{{12}}', v.indexed_at DESC, v.id DESC LIMIT {limit}"
        )
        .select_as()
        .await?;
        // Requests are kept in flight individually rather than in waves, so one
        // slow version does not hold up the rest, and a failing one does not
        // discard the batch around it.
        let mut failure = None;
        let registry = Arc::new(Registry::new());
        let mut fetched = stream::iter(versions.into_iter().map(|pending| {
            let registry = Arc::clone(&registry);
            async move {
                let fetched = fetch_version(&registry, &pending, true, true).await;
                (pending.id, fetched)
            }
        }))
        .buffer_unordered(settings.concurrency.max(1) as usize);
        while let Some((id, result)) = fetched.next().await {
            match result {
                Ok(fetched) => store_version(id, &fetched).await?,
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

/// What the proxy serves for one version. Fetching and storing are kept apart:
/// the requests run concurrently, the writes run one after another on the
/// connection the job holds.
#[derive(Default)]
struct FetchedVersion {
    manifest: Option<String>,
    manifest_wanted: bool,
    info: Option<Value>,
    info_wanted: bool,
}

async fn fetch_version(
    registry: &Registry,
    version: &PendingVersion,
    manifest_wanted: bool,
    info_wanted: bool,
) -> Result<FetchedVersion> {
    let mut fetched = FetchedVersion {
        manifest_wanted,
        info_wanted,
        ..FetchedVersion::default()
    };
    if manifest_wanted {
        fetched.manifest = registry.manifest(&version.path, &version.version).await?;
    }
    if info_wanted {
        fetched.info = registry.info(&version.path, &version.version).await?;
    }
    Ok(fetched)
}

async fn store_version(id: i64, fetched: &FetchedVersion) -> Result<()> {
    if fetched.manifest_wanted {
        store_manifest(id, fetched.manifest.as_deref()).await?;
    }
    if fetched.info_wanted {
        let mut info = fetched.info.clone();
        if let Some(info) = &mut info {
            crate::nul::strip(info);
        }
        let checked_at = laravel::now().timestamp();
        db::query!(
            "UPDATE go_registry.versions SET info={info}, info_checked_at={checked_at} WHERE id={id}"
        )
        .statement()
        .await?;
    }
    Ok(())
}

/// The details of a Go module are the go.mod and the info of its latest indexed version.
#[derive(Queueable)]
pub struct FetchModuleDetails;

#[derive(db::FromRow)]
struct ModuleDetails {
    module_id: i64,
    id: Option<i64>,
    path: String,
    version: Option<String>,
    manifest_pending: bool,
    info_missing: bool,
}

#[job(queue = "go", unique_for = 15.minutes(), tries = 3, backoff = 2.minutes(), timeout = 10.minutes())]
impl FetchModuleDetails {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let config = laravel::config();
        let settings = config.section::<Settings>();
        let limit = settings.modules_per_job;
        let modules: Vec<ModuleDetails> = db::query!(
            "SELECT m.id AS module_id, v.id, m.path, v.version,
                    coalesce(v.manifest_status = 'pending', false) AS manifest_pending,
                    coalesce(v.info_checked_at IS NULL, false) AS info_missing
             FROM go_registry.modules m
             LEFT JOIN LATERAL (SELECT id, version, manifest_status, info_checked_at FROM go_registry.versions
                                WHERE module_id = m.id ORDER BY id DESC LIMIT 1) v ON true
             WHERE m.details_checked_at IS NULL ORDER BY m.id LIMIT {limit}"
        )
        .select_as()
        .await?;
        // A module whose request failed stays unchecked, but it must not hold
        // back the rest of its batch.
        let mut failure = None;
        let registry = Arc::new(Registry::new());
        let mut fetched = stream::iter(modules.into_iter().map(|module| {
            let registry = Arc::clone(&registry);
            let path = module.path.clone();
            let latest = match (module.id, module.version) {
                (Some(id), Some(version)) => Some(PendingVersion {
                    id,
                    path: module.path,
                    version,
                }),
                _ => None,
            };
            async move {
                let result = match latest {
                    Some(latest) => fetch_version(
                        &registry,
                        &latest,
                        module.manifest_pending,
                        module.info_missing,
                    )
                    .await
                    .map(|fetched| Some((latest.id, fetched))),
                    None => Ok(None),
                };
                (module.module_id, path, result)
            }
        }))
        .buffer_unordered(settings.concurrency.max(1) as usize);
        while let Some((module_id, path, result)) = fetched.next().await {
            match result {
                Ok(latest) => {
                    let origin = latest
                        .as_ref()
                        .and_then(|(_, fetched)| fetched.info.as_ref().and_then(origin_url));
                    if let Some((id, fetched)) = latest {
                        store_version(id, &fetched).await?;
                    }
                    report_module(origin, &path).await?;
                    let checked_at = laravel::now().timestamp();
                    db::query!(
                        "UPDATE go_registry.modules SET details_checked_at={checked_at} WHERE id={module_id}"
                    )
                    .statement()
                    .await?;
                }
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        finalize().await?;
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

/// Records once that every module known at this point has its details. Modules the
/// index adds later are regular work and do not reopen the initialization.
async fn finalize() -> Result<()> {
    let finalized_at = laravel::now().timestamp();
    db::query!(
        "UPDATE go_registry.sync_state SET finalized_at = {finalized_at}
         WHERE finalized_at IS NULL AND caught_up
         AND NOT EXISTS (SELECT 1 FROM go_registry.modules WHERE details_checked_at IS NULL)"
    )
    .statement()
    .await?;
    Ok(())
}

async fn store_manifest(id: i64, raw: Option<&str>) -> Result<()> {
    let go_mod = raw.map(|text| text.replace('\0', ""));
    let parsed = go_mod
        .as_deref()
        .and_then(|text| text.parse::<GoMod>().ok())
        .filter(|manifest| !manifest.module.is_empty());
    let (status, go_version, toolchain, dependencies) = match parsed {
        Some(manifest) => (
            "parsed",
            manifest.go,
            manifest.toolchain,
            Some(Value::Array(
                manifest
                    .require
                    .iter()
                    .map(|dependency| {
                        json!({
                            "path": dependency.module.module_path,
                            "version": dependency.module.version,
                            "indirect": dependency.indirect,
                        })
                    })
                    .collect(),
            )),
        ),
        // The index lists this version, so keep the row and record that the
        // proxy serves no manifest for it instead of dropping it from the
        // catalog.
        None if raw.is_none() => ("unavailable", None, None, None),
        None => ("unparsed", None, None, None),
    };
    let checked_at = laravel::now().timestamp();
    db::query!(
        "WITH checked AS (
             UPDATE go_registry.versions SET manifest_status={status}, checked_at={checked_at},
                 go_mod={go_mod}, go_version={go_version}, toolchain={toolchain}, dependencies={dependencies}
             WHERE id={id} AND manifest_status='pending' RETURNING manifest_status
         )
         UPDATE go_registry.sync_state SET last_manifest_at={checked_at},
             parsed_manifests=parsed_manifests+(SELECT count(*) FROM checked WHERE manifest_status='parsed'),
             unavailable_manifests=unavailable_manifests+(SELECT count(*) FROM checked WHERE manifest_status='unavailable'),
             unparsed_manifests=unparsed_manifests+(SELECT count(*) FROM checked WHERE manifest_status='unparsed')
         WHERE EXISTS (SELECT 1 FROM checked)"
    ).statement().await?;
    Ok(())
}

#[derive(Queueable)]
pub struct FetchVulnerabilities;

#[job(queue = "go", unique_for = 2.hours(), tries = 3, backoff = 5.minutes(), timeout = 10.minutes())]
impl FetchVulnerabilities {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let registry = Registry::new();
        let modules = registry.vulnerabilities().await?;
        store_vulnerabilities(modules).await?;
        let fetched_at = laravel::now().timestamp();
        db::query!(
            "UPDATE go_registry.sync_state SET last_manifest_at = coalesce(last_manifest_at, {fetched_at})"
        )
        .statement()
        .await?;
        Ok(())
    }
}

/// Keeps one row per module with everything the index says about it. A module that leaves the
/// index keeps its last data and is marked as removed.
async fn store_vulnerabilities(mut modules: Value) -> Result<()> {
    crate::nul::strip(&mut modules);
    let complete = modules.as_array().is_some_and(|modules| {
        !modules.is_empty() && modules.iter().all(|module| module["path"].is_string())
    });
    if !complete {
        return Err(Error::msg("Invalid Go vulnerability index"));
    }
    db::transaction(async |_| {
        db::query!(
            "INSERT INTO go_registry.vulnerabilities (path, data)
             SELECT DISTINCT ON (module->>'path') module->>'path', module
             FROM jsonb_array_elements({modules}::jsonb) module
             ON CONFLICT (path) DO UPDATE SET data = excluded.data, fetched_at = excluded.fetched_at,
                 removed_at = NULL"
        )
        .statement()
        .await?;
        db::query!(
            "UPDATE go_registry.vulnerabilities SET removed_at = now()
             WHERE removed_at IS NULL AND path NOT IN (
                 SELECT module->>'path' FROM jsonb_array_elements({modules}::jsonb) module
             )"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}
