use datio_sync::Phase;
use laravel::db;
use laravel::time::{Dates, Timestamp, ZonedDateTime};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct QueueStatus {
    pub waiting: i64,
    pub running: i64,
    pub failed: i64,
    pub avg_ms: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Completeness {
    pub name: String,
    pub count: i64,
    pub total: i64,
    pub percent: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Fact {
    pub name: String,
    pub value: String,
    pub stale: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub source: String,
    pub message: String,
    pub since: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceStatus {
    pub key: String,
    pub name: String,
    pub host: String,
    pub mode: String,
    pub phase: Option<String>,
    pub progress: f64,
    pub eta_seconds: Option<i64>,
    pub errors: i64,
    pub enabled: bool,
    pub completeness: Vec<Completeness>,
    pub freshness: Vec<Fact>,
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Dashboard {
    pub updated_at: String,
    pub queues: QueueStatus,
    pub sources: Vec<SourceStatus>,
    pub problems: Vec<Problem>,
}

pub async fn dashboard() -> laravel::Result<Dashboard> {
    let queues = queues().await?;
    let sources = vec![
        packagist().await?,
        crates_io().await?,
        go().await?,
        npm().await?,
        planned("github", "GitHub", "github.com"),
        planned("gitlab", "GitLab", "gitlab.com"),
        planned("docker-hub", "Docker Hub", "hub.docker.com"),
        planned("pypi", "PyPI", "pypi.org"),
        planned("hex", "Hex.pm", "hex.pm"),
        planned("youtube", "YouTube", "youtube.com"),
    ];
    let mut problems: Vec<Problem> = sources
        .iter()
        .flat_map(|source| source.problems.clone())
        .collect();
    if queues.failed > 0 {
        problems.push(Problem {
            source: "queues".into(),
            message: format!("{} failed jobs", queues.failed),
            since: None,
        });
    }
    Ok(Dashboard {
        updated_at: laravel::now().format("%Y-%m-%d %H:%M UTC"),
        queues,
        sources,
        problems,
    })
}

pub async fn source(key: &str) -> laravel::Result<Option<SourceStatus>> {
    Ok(match key {
        "packagist" => Some(packagist().await?),
        "crates-io" => Some(crates_io().await?),
        "go" => Some(go().await?),
        "npm" => Some(npm().await?),
        "github" => Some(planned("github", "GitHub", "github.com")),
        "gitlab" => Some(planned("gitlab", "GitLab", "gitlab.com")),
        "docker-hub" => Some(planned("docker-hub", "Docker Hub", "hub.docker.com")),
        "pypi" => Some(planned("pypi", "PyPI", "pypi.org")),
        "hex" => Some(planned("hex", "Hex.pm", "hex.pm")),
        "youtube" => Some(planned("youtube", "YouTube", "youtube.com")),
        _ => None,
    })
}

pub async fn queues() -> laravel::Result<QueueStatus> {
    let waiting = count_or_zero("SELECT count(*) FROM jobs WHERE reserved_at IS NULL").await;
    let running = count_or_zero("SELECT count(*) FROM jobs WHERE reserved_at IS NOT NULL").await;
    let failed = count_or_zero("SELECT count(*) FROM failed_jobs").await;
    Ok(QueueStatus {
        waiting,
        running,
        failed,
        avg_ms: None,
    })
}

async fn packagist() -> laravel::Result<SourceStatus> {
    let config = laravel::config();
    let settings = config.section::<datio_source_packagist::Settings>();
    if !schema_ready("packagist").await {
        return Ok(empty_source(
            "packagist",
            "Packagist",
            "packagist.org",
            settings.enabled,
            "initializing".into(),
        ));
    }
    let packages =
        count("SELECT count(*) FROM packagist.packages WHERE deleted_at IS NULL").await?;
    let details =
        count("SELECT count(*) FROM packagist.packages WHERE deleted_at IS NULL AND details_fetched_at IS NOT NULL")
            .await?;
    let versions = count(
        "SELECT count(*) FROM packagist.versions v JOIN packagist.packages p ON p.id = v.package_id WHERE v.deleted_at IS NULL AND p.deleted_at IS NULL",
    )
    .await?;
    let changes_at =
        timestamp("SELECT updated_at FROM packagist.sync_state WHERE name = 'changes'").await?;
    let now = laravel::now();
    let stale = feed_stale(&now, changes_at, 24 * 60);
    let progress = percent(details, packages);
    let mut problems = Vec::new();
    if settings.enabled && !settings.contact() {
        problems.push(problem(
            "packagist",
            "User-Agent needs a mailto contact",
            None,
        ));
    }
    if stale {
        problems.push(problem(
            "packagist",
            "Change feed is stale",
            changes_at.map(|time| time.format("%Y-%m-%d %H:%M UTC")),
        ));
    }
    Ok(SourceStatus {
        key: "packagist".into(),
        name: "Packagist".into(),
        host: "packagist.org".into(),
        mode: datio_source_packagist::mode()
            .await
            .map(|mode| mode.label().to_owned())
            .unwrap_or_else(|_| "initializing".into()),
        phase: phase_label(datio_source_packagist::phase().await.ok().flatten()),
        progress,
        eta_seconds: eta(packages.saturating_sub(details), 1),
        errors: problems.len() as i64,
        enabled: settings.enabled,
        completeness: vec![
            completeness("Package index", packages, packages.max(1)),
            completeness("Package details", details, packages.max(1)),
            completeness("Versions", versions, versions.max(1)),
        ],
        freshness: vec![fact("Change feed", stamp(changes_at), stale)],
        problems,
    })
}

async fn crates_io() -> laravel::Result<SourceStatus> {
    let config = laravel::config();
    let settings = config.section::<datio_source_crates_io::Settings>();
    if !schema_ready("crates_io").await {
        return Ok(empty_source(
            "crates-io",
            "crates.io",
            "crates.io",
            settings.enabled,
            "initializing".into(),
        ));
    }
    let crates = count("SELECT count(*) FROM crates_io.crates WHERE removed_at IS NULL").await?;
    let versions = count("SELECT count(*) FROM crates_io.versions").await?;
    let dump = timestamp("SELECT snapshot_at FROM crates_io.dump_import").await?;
    let changes =
        timestamp("SELECT finished_at FROM crates_io.sync_state WHERE name = 'changes'").await?;
    let pending =
        count("SELECT count(*) FROM crates_io.pending_crates WHERE processed_at IS NULL").await?;
    let progress = if dump.is_some() {
        percent(crates.saturating_sub(pending), crates.max(1))
    } else {
        0.0
    };
    let now = laravel::now();
    let stale = feed_stale(&now, changes, 60);
    let mut problems = Vec::new();
    if settings.enabled && !settings.configured() {
        problems.push(problem(
            "crates-io",
            "User-Agent needs a mailto contact",
            None,
        ));
    }
    if dump.is_none() {
        problems.push(problem("crates-io", "Database dump is not imported", None));
    }
    if stale {
        problems.push(problem(
            "crates-io",
            "Change feed is stale",
            changes.map(|time| time.format("%Y-%m-%d %H:%M UTC")),
        ));
    }
    Ok(SourceStatus {
        key: "crates-io".into(),
        name: "crates.io".into(),
        host: "crates.io".into(),
        mode: datio_source_crates_io::mode()
            .await
            .map(|mode| mode.label().to_owned())
            .unwrap_or_else(|_| "initializing".into()),
        phase: phase_label(datio_source_crates_io::phase().await.ok().flatten()),
        progress,
        eta_seconds: eta(pending, 30),
        errors: problems.len() as i64,
        enabled: settings.enabled,
        completeness: vec![
            completeness("Dump", i64::from(dump.is_some()), 1),
            completeness("Crates", crates, crates.max(1)),
            completeness("Versions", versions, versions.max(1)),
        ],
        freshness: vec![
            fact("Dump snapshot", stamp(dump), false),
            fact("Change feed", stamp(changes), stale),
        ],
        problems,
    })
}

async fn go() -> laravel::Result<SourceStatus> {
    let config = laravel::config();
    let settings = config.section::<datio_source_go::Settings>();
    if !schema_ready("go_registry").await {
        return Ok(empty_source(
            "go",
            "Go modules",
            "proxy.golang.org",
            settings.enabled,
            "initializing".into(),
        ));
    }
    let catalog = datio_source_go::catalog().await?;
    let checked =
        count("SELECT count(*) FROM go_registry.modules WHERE details_checked_at IS NOT NULL")
            .await?;
    let progress = percent(checked, catalog.modules.max(1));
    let now = laravel::now();
    let stale = feed_stale(&now, catalog.last_index_poll_at, 60);
    let mut problems = Vec::new();
    if stale {
        problems.push(problem(
            "go",
            "Index has not been polled",
            catalog
                .last_index_poll_at
                .map(|time| time.format("%Y-%m-%d %H:%M UTC")),
        ));
    }
    Ok(SourceStatus {
        key: "go".into(),
        name: "Go modules".into(),
        host: "proxy.golang.org".into(),
        mode: datio_source_go::mode()
            .await
            .map(|mode| mode.label().to_owned())
            .unwrap_or_else(|_| "initializing".into()),
        phase: phase_label(datio_source_go::phase().await.ok().flatten()),
        progress,
        eta_seconds: eta(catalog.modules.saturating_sub(checked), 1),
        errors: problems.len() as i64,
        enabled: settings.enabled,
        completeness: vec![
            completeness("Modules", catalog.modules, catalog.modules.max(1)),
            completeness("Details", checked, catalog.modules.max(1)),
            completeness(
                "Manifests",
                catalog.parsed_manifests,
                catalog.versions.max(1),
            ),
        ],
        freshness: vec![
            fact("Index poll", stamp(catalog.last_index_poll_at), stale),
            fact("Manifests", stamp(catalog.last_manifest_at), false),
        ],
        problems,
    })
}

async fn npm() -> laravel::Result<SourceStatus> {
    let config = laravel::config();
    let settings = config.section::<datio_source_npm::Settings>();
    if !schema_ready("npm_registry").await {
        return Ok(empty_source(
            "npm",
            "npm",
            "npmjs.com",
            settings.enabled,
            "initializing".into(),
        ));
    }
    let catalog = datio_source_npm::catalog().await?;
    let progress = percent(catalog.enriched, catalog.packages.max(1));
    let now = laravel::now();
    let stale = feed_stale(&now, catalog.last_poll_at, 60);
    let mut problems = Vec::new();
    if stale {
        problems.push(problem(
            "npm",
            "Change feed is stale",
            catalog
                .last_poll_at
                .map(|time| time.format("%Y-%m-%d %H:%M UTC")),
        ));
    }
    Ok(SourceStatus {
        key: "npm".into(),
        name: "npm".into(),
        host: "npmjs.com".into(),
        mode: datio_source_npm::mode()
            .await
            .map(|mode| mode.label().to_owned())
            .unwrap_or_else(|_| "initializing".into()),
        phase: phase_label(datio_source_npm::phase().await.ok().flatten()),
        progress,
        eta_seconds: eta(catalog.packages.saturating_sub(catalog.enriched), 1),
        errors: problems.len() as i64,
        enabled: settings.enabled,
        completeness: vec![
            completeness("Packages", catalog.packages, catalog.packages.max(1)),
            completeness("Details", catalog.enriched, catalog.packages.max(1)),
            completeness(
                "Downloads",
                catalog.downloads_tracked,
                catalog.packages.max(1),
            ),
        ],
        freshness: vec![
            fact("Change feed", stamp(catalog.last_poll_at), stale),
            fact("Details", stamp(catalog.last_details_at), false),
        ],
        problems,
    })
}

fn planned(key: &str, name: &str, host: &str) -> SourceStatus {
    SourceStatus {
        key: key.into(),
        name: name.into(),
        host: host.into(),
        mode: "disabled".into(),
        phase: None,
        progress: 0.0,
        eta_seconds: None,
        errors: 0,
        enabled: false,
        completeness: Vec::new(),
        freshness: vec![fact("Status", "No data yet".into(), false)],
        problems: Vec::new(),
    }
}

fn empty_source(key: &str, name: &str, host: &str, enabled: bool, mode: String) -> SourceStatus {
    SourceStatus {
        key: key.into(),
        name: name.into(),
        host: host.into(),
        mode: if enabled { mode } else { "disabled".into() },
        phase: None,
        progress: 0.0,
        eta_seconds: None,
        errors: 0,
        enabled,
        completeness: Vec::new(),
        freshness: vec![fact("Schema", "Not migrated".into(), false)],
        problems: Vec::new(),
    }
}

fn phase_label(phase: Option<Phase>) -> Option<String> {
    phase.map(|phase| phase.label().to_owned())
}

fn completeness(name: &str, count: i64, total: i64) -> Completeness {
    Completeness {
        name: name.into(),
        count,
        total,
        percent: percent(count, total),
    }
}

fn fact(name: &str, value: String, stale: bool) -> Fact {
    Fact {
        name: name.into(),
        value,
        stale,
    }
}

fn problem(source: &str, message: &str, since: Option<String>) -> Problem {
    Problem {
        source: source.into(),
        message: message.into(),
        since,
    }
}

fn percent(count: i64, total: i64) -> f64 {
    if total <= 0 {
        0.0
    } else {
        (100.0 * count as f64 / total as f64).clamp(0.0, 100.0)
    }
}

fn eta(remaining: i64, per_minute: i64) -> Option<i64> {
    if remaining <= 0 || per_minute <= 0 {
        None
    } else {
        Some(remaining.saturating_mul(60) / per_minute)
    }
}

fn stamp(value: Option<Timestamp>) -> String {
    value.map_or_else(
        || "Not synced".into(),
        |time| time.format("%Y-%m-%d %H:%M UTC"),
    )
}

fn feed_stale(now: &ZonedDateTime, last: Option<Timestamp>, minutes: i64) -> bool {
    last.is_some_and(|time| now.timestamp().as_second() - time.as_second() > minutes * 60)
}

async fn schema_ready(schema: &str) -> bool {
    db::query!("SELECT 1 FROM information_schema.schemata WHERE schema_name = {schema}")
        .scalar::<i32>()
        .await
        .ok()
        .flatten()
        .is_some()
}

async fn count(sql: &'static str) -> laravel::Result<i64> {
    let connection = db::default_connection()?;
    Ok(connection.query(sql).scalar::<i64>().await?.unwrap_or(0))
}

async fn count_or_zero(sql: &'static str) -> i64 {
    count(sql).await.unwrap_or(0)
}

async fn timestamp(sql: &'static str) -> laravel::Result<Option<Timestamp>> {
    let connection = db::default_connection()?;
    connection.query(sql).scalar::<Timestamp>().await
}
