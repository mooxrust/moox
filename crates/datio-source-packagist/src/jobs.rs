use crate::{
    Settings,
    client::{Packagist, expand, package},
    import::{self, array, invalid, text},
};
use datio_sync::{Mode, Phase, Progress, derive};
use laravel::time::ToSpan;
use laravel::{
    Error, Result, db,
    queue::{Queueable, job},
};
use serde_json::{Value, json};
use std::{collections::HashSet, time::UNIX_EPOCH};

const DETAIL_BATCH: i64 = 40;
const DETAILS_STALE_DAYS: i64 = 7;
const BACKLOG_AFTER_MINUTES: i64 = 24 * 60;

pub fn enabled() -> bool {
    laravel::config().section::<Settings>().enabled
}

pub async fn mode() -> Result<Mode> {
    Ok(derive(progress().await?))
}

pub async fn phase() -> Result<Option<Phase>> {
    let progress = progress().await?;
    if derive(progress) != Mode::Initializing {
        return Ok(None);
    }
    if !progress.index_complete {
        return Ok(Some(Phase::Index));
    }
    if !progress.details_complete {
        return Ok(Some(Phase::Details));
    }
    Ok(Some(Phase::Done))
}

async fn progress() -> Result<Progress> {
    let index_complete = cursor("index").await?.is_some();
    let packages = db::query!("select count(*) from packagist.packages where deleted_at is null")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let details = db::query!(
        "select count(*) from packagist.packages where deleted_at is null and details_fetched_at is not null"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let changes_at = db::query!("select updated_at from packagist.sync_state where name='changes'")
        .scalar::<laravel::time::Timestamp>()
        .await?;
    let lag_minutes =
        changes_at.map(|time| (laravel::now().timestamp().as_second() - time.as_second()) / 60);
    Ok(Progress {
        index_complete,
        details_complete: index_complete && packages > 0 && details >= packages,
        history_complete: true,
        dump_running: false,
        lag_minutes,
        backlog_after_minutes: BACKLOG_AFTER_MINUTES,
    })
}

async fn cursor(name: &str) -> Result<Option<i64>> {
    db::query!("select cursor from packagist.sync_state where name={name}")
        .scalar()
        .await
}
async fn record(name: &str, value: i64) -> Result<()> {
    db::query!(
        "insert into packagist.sync_state(name,cursor) values({name},{value})
        on conflict(name) do update set cursor=excluded.cursor,updated_at=now()"
    )
    .statement()
    .await?;
    Ok(())
}

#[derive(Queueable)]
pub struct DiscoverPackages {
    pub full: bool,
    pub revalidate: bool,
    pub after: Option<i64>,
}
#[job(queue = "packagist", tries=3,backoff=30.seconds(),timeout=10.minutes())]
impl DiscoverPackages {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let client = laravel::resolve::<Packagist>().await?;
        if self.after.is_none() {
            if cursor("changes").await?.is_none() {
                let stamp = client.changes(None).await?["timestamp"]
                    .as_i64()
                    .ok_or_else(invalid)?;
                record("changes", stamp).await?;
            }
            let list = client
                .list(None, None, &["type", "repository", "abandoned"])
                .await?;
            if let Some(names) = list.get("packageNames") {
                let names = array(names)?;
                if names.is_empty() {
                    return Err(invalid());
                }
                for name in names {
                    package(text(name)?)?;
                }
                for group in names.chunks(5000) {
                    let batch = json!(group);
                    db::query!(
                        "insert into packagist.packages(name,vendor,package_name)
                        select n,split_part(n,'/',1),split_part(n,'/',2)
                        from jsonb_array_elements_text({batch}::jsonb) n
                        on conflict(name) do update set deleted_at=null where packages.deleted_at is not null"
                    )
                    .statement()
                    .await?;
                }
            } else {
                for (name, row) in list
                    .get("packages")
                    .unwrap_or(&list["package"])
                    .as_object()
                    .ok_or_else(invalid)?
                {
                    import::summary(name, row).await?;
                }
            }
            let now = laravel::now().timestamp().as_second();
            record("index", now).await?;
        }
        if self.revalidate {
            let after = self.after.unwrap_or(0);
            let rows = db::query!(
                "select id,name from packagist.packages where id>{after} and deleted_at is null order by id limit 100"
            )
            .select()
            .await?;
            for row in &rows {
                let name: String = row.try_get("name")?;
                FetchPackageMetadata {
                    name: name.clone(),
                    minimum: None,
                }
                .dispatch()
                .await?;
                FetchPackageDevelopmentMetadata {
                    name,
                    minimum: None,
                }
                .dispatch()
                .await?;
            }
            if rows.len() == 100 {
                DiscoverPackages {
                    after: Some(rows[99].try_get("id")?),
                    ..self
                }
                .dispatch()
                .await?;
            }
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct FetchPackage {
    pub name: String,
}
// The client retries a request up to three times with a 30-second transport
// timeout each, so one call can take about 90 seconds. A job timeout below that
// kills the job while its own client is still working, which is what happened
// on 2026-12-24 when Packagist went slow.
#[job(queue = "packagist", tries=3,backoff=30.seconds(),timeout=3.minutes(), unique_for = 6.hours())]
impl FetchPackage {
    fn unique_id(&self) -> String {
        self.name.clone()
    }
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let Some(mut data) = laravel::resolve::<Packagist>()
            .await?
            .details(&self.name)
            .await?
        else {
            mark_deleted(&self.name).await?;
            return Ok(());
        };
        let mut raw = data
            .as_object_mut()
            .ok_or_else(invalid)?
            .remove("package")
            .ok_or_else(invalid)?;
        if !data.as_object().unwrap().is_empty() {
            raw.as_object_mut()
                .ok_or_else(invalid)?
                .insert("_response".into(), data);
        }
        db::transaction(async |_| import::details(&self.name, &raw).await).await
    }
}

#[derive(Queueable)]
pub struct FetchPackageMetadata {
    pub name: String,
    pub minimum: Option<i64>,
}
#[job(queue = "packagist", tries=4,backoff=10.seconds(),timeout=3.minutes())]
impl FetchPackageMetadata {
    pub async fn handle(self) -> Result<()> {
        metadata(self.name, false, self.minimum).await
    }
}
#[derive(Queueable)]
pub struct FetchPackageDevelopmentMetadata {
    pub name: String,
    pub minimum: Option<i64>,
}
#[job(queue = "packagist", tries=4,backoff=10.seconds(),timeout=3.minutes())]
impl FetchPackageDevelopmentMetadata {
    pub async fn handle(self) -> Result<()> {
        metadata(self.name, true, self.minimum).await
    }
}
/// Record that Packagist no longer serves a package. Keeping it pending instead
/// would retry a permanently absent package on every refresh cycle.
async fn mark_deleted(name: &str) -> Result<()> {
    db::query!(
        "update packagist.versions set deleted_at=now()
        where package_id=(select id from packagist.packages where name={name}) and deleted_at is null"
    )
    .statement()
    .await?;
    db::query!(
        "update packagist.packages set deleted_at=now(),dev_modified=null,stable_modified=null
        where name={name} and deleted_at is null"
    )
    .statement()
    .await?;
    Ok(())
}

fn epoch(date: &str) -> Option<i64> {
    Some(
        httpdate::parse_http_date(date)
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_secs() as i64,
    )
}
async fn metadata(name: String, dev: bool, minimum: Option<i64>) -> Result<()> {
    if !enabled() {
        return Ok(());
    }
    let previous = db::query!(
        "select case when {dev} then dev_modified else stable_modified end
        from packagist.packages where name={name} and deleted_at is null"
    )
    .scalar::<Option<String>>()
    .await?
    .flatten();
    if let Some(time) = minimum
        && previous
            .as_deref()
            .and_then(epoch)
            .is_some_and(|t| t >= time)
    {
        return Ok(());
    }
    let reply = laravel::resolve::<Packagist>()
        .await?
        .metadata(&name, dev, previous.as_deref())
        .await?;
    if reply.status == 404 {
        mark_deleted(&name).await?;
        return Ok(());
    }
    let minimum = minimum.max(previous.as_deref().and_then(epoch));
    let modified = if reply.status == 304 {
        previous
    } else {
        reply.modified
    };
    if modified.as_deref().and_then(epoch) < minimum {
        return Err(Error::msg("Packagist mirror is behind the feed"));
    }
    if reply.status == 304 {
        return Ok(());
    }
    let versions = expand(&reply.body, &name)?;
    if versions.is_empty() {
        return Ok(());
    }
    let mut envelope = reply.body;
    envelope
        .as_object_mut()
        .ok_or_else(invalid)?
        .remove("packages");
    let key = if dev { "_p2_dev" } else { "_p2" };
    let metadata = json!({key:envelope});
    db::transaction(async |_| {
        let id = import::ensure(&name).await?;
        for raw in &versions {
            if raw.get("name").is_some_and(|v| v != &name) {
                return Err(invalid());
            }
            import::version(id, raw, dev).await?;
        }
        db::query!(
            "update packagist.packages set data=data || {metadata}::jsonb,deleted_at=null,
            stable_modified=case when {dev} then stable_modified else {modified} end,
            dev_modified=case when {dev} then {modified} else dev_modified end,
            updated_at=now() where id={id}"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}

#[derive(Queueable)]
pub struct DeriveDependents;
#[job(queue = "packagist", timeout = 10.minutes())]
impl DeriveDependents {
    pub async fn handle(self) -> Result<()> {
        db::query!(
            "insert into packagist.dependents(package_id,dependent_package_name,data)
             select distinct target.id, source.name, '{{}}'::jsonb
             from packagist.dependencies d
             join packagist.versions v on v.id = d.version_id and v.deleted_at is null
             join packagist.packages source on source.id = v.package_id and source.deleted_at is null
             join packagist.packages target on target.name = d.name and target.deleted_at is null
             on conflict(package_id,dependent_package_name) do update set fetched_at=now()"
        )
        .statement()
        .await?;
        db::query!(
            "delete from packagist.dependents d
             where not exists (
                 select 1 from packagist.dependencies dep
                 join packagist.versions v on v.id = dep.version_id and v.deleted_at is null
                 join packagist.packages source on source.id = v.package_id and source.deleted_at is null
                 join packagist.packages target on target.id = d.package_id and target.name = dep.name
                 where source.name = d.dependent_package_name
             )"
        )
        .statement()
        .await?;
        db::query!(
            "update packagist.packages set dependents_checked_at=now() where deleted_at is null"
        )
        .statement()
        .await?;
        Ok(())
    }
}

#[derive(Queueable)]
pub struct QueuePackageRefresh;
#[job(queue = "packagist", timeout = 2.minutes())]
impl QueuePackageRefresh {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        laravel::cache::lock("packagist:dispatcher", 2.minutes())?
            .get(async || refresh().await)
            .await?;
        Ok(())
    }
}
async fn refresh() -> Result<()> {
    if cursor("index").await?.is_none() {
        DiscoverPackages {
            full: false,
            revalidate: false,
            after: None,
        }
        .dispatch()
        .await?;
        return Ok(());
    }
    let names: Vec<String> = db::query!(
        "with next as (select id from packagist.packages where deleted_at is null
             and (details_fetched_at is null or details_fetched_at < now() - make_interval(days => {DETAILS_STALE_DAYS}::int))
             and (details_queued_at is null or details_queued_at < now() - interval '6 hours')
             order by details_fetched_at nulls first, id limit {DETAIL_BATCH})
         update packagist.packages p set details_queued_at=now() from next where p.id=next.id returning p.name"
    )
    .select_as()
    .await?;
    for name in names {
        FetchPackage { name }.dispatch().await?;
    }
    if cursor("advisories-bootstrapped").await?.is_none() {
        FetchSecurityAdvisories { names: vec![] }.dispatch().await?;
    }
    Ok(())
}

pub(crate) async fn dispatch_locally() -> Result<()> {
    let settings = laravel::config().section::<Settings>().clone();
    if !enabled() || !settings.contact() {
        return Ok(());
    }
    laravel::queue::dispatch(QueuePackageRefresh).await?;
    due("packagist:dispatch:sync", 10.minutes(), SyncChanges).await?;
    due(
        "packagist:dispatch:statistics",
        24.hours(),
        FetchGlobalStatistics,
    )
    .await?;
    due(
        "packagist:dispatch:advisories",
        1.hours(),
        FetchSecurityAdvisories { names: vec![] },
    )
    .await?;
    due(
        "packagist:dispatch:popular",
        24.hours(),
        FetchPopularPackages { page: 1 },
    )
    .await?;
    due(
        "packagist:dispatch:dependents",
        24.hours(),
        DeriveDependents,
    )
    .await?;
    due(
        "packagist:dispatch:repositories",
        1.minutes(),
        HarvestRepositories,
    )
    .await?;
    due(
        "packagist:dispatch:laravel-repositories",
        1.minutes(),
        HarvestLaravelRepositories,
    )
    .await?;
    Ok(())
}

#[derive(db::FromRow)]
struct HarvestRow {
    id: i64,
    repository: String,
}

#[derive(Queueable)]
pub struct HarvestRepositories;

#[job(queue = "packagist", unique_for = 5.minutes(), tries = 3, backoff = 30.seconds(), timeout = 2.minutes())]
impl HarvestRepositories {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let after = cursor("repositories").await?.unwrap_or(0);
        let rows: Vec<HarvestRow> = db::query!(
            "SELECT id, repository FROM packagist.packages
             WHERE id > {after} AND deleted_at IS NULL AND repository IS NOT NULL
             ORDER BY id LIMIT 500"
        )
        .select_as()
        .await?;
        let mut last = after;
        for row in rows {
            datio_source_repositories::report(&row.repository, "packagist").await?;
            last = row.id;
        }
        if last != after {
            record("repositories", last).await?;
        }
        Ok(())
    }
}
/// Packages checked per run. The whole catalog takes less than two hours.
const LARAVEL_BATCH: i64 = 5_000;

#[derive(db::FromRow)]
struct LaravelRow {
    id: i64,
    repository: String,
    laravel: bool,
}

/// Reports the repositories of Laravel packages ahead of all others, once per day for the whole
/// catalog, so that new packages and packages that adopt Laravel are found as well.
#[derive(Queueable)]
pub struct HarvestLaravelRepositories;

#[job(queue = "packagist", unique_for = 5.minutes(), tries = 3, backoff = 30.seconds(), timeout = 4.minutes())]
impl HarvestLaravelRepositories {
    pub async fn handle(self) -> Result<()> {
        const CURSOR: &str = "laravel-repositories";
        if !enabled() {
            return Ok(());
        }
        let finished_today = db::query!(
            "SELECT EXISTS (SELECT 1 FROM packagist.sync_state
             WHERE name = {CURSOR} AND cursor = 0 AND updated_at > now() - interval '1 day')"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if finished_today {
            return Ok(());
        }
        let after = cursor(CURSOR).await?.unwrap_or(0);
        let rows: Vec<LaravelRow> = db::query!(
            "SELECT p.id, p.repository,
                    p.name LIKE '%laravel%' OR EXISTS (
                        SELECT 1 FROM packagist.versions v
                        WHERE v.package_id = p.id AND v.deleted_at IS NULL AND (
                            EXISTS (
                                SELECT 1 FROM packagist.dependencies d
                                WHERE d.version_id = v.id AND d.type IN ('require', 'require-dev')
                                  AND (d.name IN ('laravel/framework', 'laravel/lumen-framework')
                                       OR d.name LIKE 'illuminate/%')
                            ) OR EXISTS (
                                SELECT 1 FROM packagist.version_keyword vk
                                JOIN packagist.keywords k ON k.id = vk.keyword_id
                                WHERE vk.version_id = v.id AND lower(k.name) = 'laravel'
                            )
                        )
                    ) AS laravel
             FROM packagist.packages p
             WHERE p.id > {after} AND p.deleted_at IS NULL AND p.repository IS NOT NULL
             ORDER BY p.id LIMIT {LARAVEL_BATCH}"
        )
        .select_as()
        .await?;
        for row in rows.iter().filter(|row| row.laravel) {
            datio_source_repositories::report_first(&row.repository, "packagist").await?;
        }
        // Zero marks a finished pass.
        record(CURSOR, rows.last().map_or(0, |row| row.id)).await
    }
}
async fn due(
    key: &str,
    interval: impl Into<laravel::time::ZonedDateTimeArithmetic>,
    job: impl laravel::queue::Job,
) -> Result<()> {
    if laravel::cache::add(key, true, interval).await?
        && let Err(error) = laravel::queue::dispatch(job).await
    {
        laravel::cache::forget(key).await?;
        return Err(error);
    }
    Ok(())
}

#[derive(Queueable)]
pub struct FetchPopularPackages {
    pub page: u32,
}
#[job(queue = "packagist", tries=3,backoff=30.seconds(),timeout=10.minutes())]
impl FetchPopularPackages {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let mut page = self.page.max(1);
        loop {
            let data = laravel::resolve::<Packagist>()
                .await?
                .popular(page, 100)
                .await?;
            let rows = array(&data["packages"])?;
            if rows.is_empty() {
                break;
            }
            db::transaction(async |_| {
                for row in rows {
                    import::summary(text(&row["name"])?, row).await?;
                }
                Ok(())
            })
            .await?;
            if rows.len() < 100 {
                break;
            }
            page += 1;
        }
        record("popular", laravel::now().timestamp().as_second()).await
    }
}

#[derive(Queueable)]
pub struct FetchSecurityAdvisories {
    pub names: Vec<String>,
}
#[job(queue = "packagist", tries=3,backoff=30.seconds(),timeout=10.minutes())]
impl FetchSecurityAdvisories {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let now = laravel::now().timestamp().as_second();
        let c = laravel::resolve::<Packagist>().await?;
        let data = if self.names.is_empty() {
            let since = if cursor("advisories-bootstrapped").await?.is_none() {
                0
            } else {
                cursor("security").await?.unwrap_or(0)
            };
            c.updated(since).await?
        } else {
            c.advisories(&self.names.iter().map(String::as_str).collect::<Vec<_>>())
                .await?
        };
        db::transaction(async |_| {
            if data["advisories"] != json!([]) {
                for (name, rows) in data["advisories"].as_object().ok_or_else(invalid)? {
                    for raw in array(rows)? {
                        import::advisory(raw).await?;
                    }
                    let name = name.strip_prefix("pkg:composer/").unwrap_or(name);
                    db::query!("update packagist.packages set advisory_checked_at=now() where name={name}")
                        .statement()
                        .await?;
                }
            }
            if self.names.is_empty() {
                record("security", now).await?;
                record("advisories-bootstrapped", now).await?;
            } else {
                for requested in &self.names {
                    let name = requested.strip_prefix("pkg:composer/").unwrap_or(requested);
                    if data["advisories"].get(name).is_none() && data["advisories"].get(requested).is_none() {
                        db::query!("update packagist.packages set advisory_checked_at=null where name={name}")
                            .statement()
                            .await?;
                    }
                }
            }
            Ok(())
        })
        .await
    }
}

#[derive(Queueable)]
pub struct FetchGlobalStatistics;
#[job(queue = "packagist", timeout=3.minutes())]
impl FetchGlobalStatistics {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let data = laravel::resolve::<Packagist>().await?.global().await?;
        let total = data["totals"]["downloads"].as_i64().ok_or_else(invalid)?;
        db::query!("insert into packagist.statistics(downloads_total,data) select {total},{data}::jsonb where not exists(select 1 from packagist.statistics where data={data}::jsonb)").statement().await?;
        Ok(())
    }
}

#[derive(Queueable)]
pub struct SyncChanges;
#[job(queue = "packagist", tries=3,backoff=30.seconds(),timeout=3.minutes())]
impl SyncChanges {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let since = cursor("changes").await?;
        let feed = laravel::resolve::<Packagist>()
            .await?
            .changes(since)
            .await?;
        let stamp = feed["timestamp"].as_i64().ok_or_else(invalid)?;
        if Some(stamp) < since {
            return Err(invalid());
        }
        db::transaction(async |_| {
            if since.is_some() {
                apply_changes(array(&feed["actions"])?).await?;
            }
            record("changes", stamp).await
        })
        .await
    }
}

async fn apply_changes(actions: &[Value]) -> Result<()> {
    if actions.iter().any(|a| a["type"] == "resync") {
        DiscoverPackages {
            full: false,
            revalidate: true,
            after: None,
        }
        .dispatch()
        .await?;
        return Ok(());
    }
    let mut seen = HashSet::new();
    for action in actions.iter().rev() {
        let key = text(&action["package"])?;
        let dev = key.ends_with("~dev");
        let name = key.strip_suffix("~dev").unwrap_or(key).to_owned();
        package(&name)?;
        if !seen.insert(key.to_owned()) {
            continue;
        }
        match text(&action["type"])? {
            "delete" => {
                seen.insert(format!("{name}~dev"));
                db::query!(
                    "update packagist.versions set deleted_at=now()
                    where package_id=(select id from packagist.packages where name={name}) and deleted_at is null"
                )
                .statement()
                .await?;
                db::query!(
                    "update packagist.packages set deleted_at=now(),dev_modified=null,stable_modified=null
                    where name={name} and deleted_at is null"
                )
                .statement()
                .await?;
            }
            "update" => {
                let minimum = Some(action["time"].as_i64().ok_or_else(invalid)?);
                if dev {
                    FetchPackageDevelopmentMetadata { name, minimum }
                        .dispatch()
                        .await?;
                } else {
                    FetchPackageMetadata { name, minimum }.dispatch().await?;
                }
            }
            _ => return Err(invalid()),
        }
    }
    Ok(())
}
