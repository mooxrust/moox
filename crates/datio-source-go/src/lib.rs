pub mod jobs;
mod nul;
mod proxy;

use datio_sync::{Mode, Phase, Progress, derive};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::time::{Timestamp, ToSpan};
use laravel::{Result, db};

pub struct GoProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

#[derive(Section)]
pub struct Settings {
    #[env("GO_ENABLED", default = true)]
    pub enabled: bool,
    #[env(
        "GO_USER_AGENT",
        default = "Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)"
    )]
    pub agent: String,
    /// Requests kept in flight. The proxy publishes no limit; the ceiling is
    /// the machine and its line. A version costs about 305 bytes in a `.mod`
    /// and an `.info` together, so the defaults are a few kilobytes a second.
    #[env("GO_CONCURRENCY", default = 24)]
    pub concurrency: u32,
    /// Modules per `FetchModuleDetails` run, one minute apart. Most modules in
    /// a batch need no request at all, so this is the cheapest of the three.
    #[env("GO_MODULES_PER_JOB", default = 1200)]
    pub modules_per_job: u32,
    /// Versions per `FetchManifests` run, one minute apart.
    #[env("GO_VERSIONS_PER_JOB", default = 480)]
    pub versions_per_job: u32,
}

impl ServiceProvider for GoProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        status::register(config);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());

        if !app.config().section::<Settings>().enabled {
            return;
        }
        let local = app.config().app.env.is_local();
        app.ticks()
            .every(30.seconds(), jobs::dispatch_locally)
            .name("go:dispatch")
            .when(move |host| local && host.is_worker())
            .immediately();
        if !local {
            app.schedule()
                .job(jobs::DiscoverModules)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::FetchModuleDetails)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::FetchManifests)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::FetchVulnerabilities)
                .daily()
                .on_one_runner();
            app.schedule()
                .job(jobs::HarvestRepositories)
                .every_minute()
                .on_one_runner();
        }
    }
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
    let catalog = catalog().await?;
    let details_open = db::query!(
        "SELECT EXISTS (SELECT 1 FROM go_registry.modules WHERE details_checked_at IS NULL)"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    let history_open = db::query!(
        "SELECT EXISTS (SELECT 1 FROM go_registry.versions WHERE manifest_status = 'pending' OR info_checked_at IS NULL)"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    let lag_minutes = catalog
        .last_index_poll_at
        .map(|time| (laravel::now().timestamp().as_second() - time.as_second()) / 60);
    Ok(Progress {
        index_complete: catalog.caught_up || catalog.indexed_through.is_some(),
        details_complete: catalog.caught_up && !details_open,
        history_complete: !history_open,
        dump_running: false,
        lag_minutes,
        backlog_after_minutes: 60,
    })
}

#[derive(db::FromRow)]
pub struct Catalog {
    pub modules: i64,
    pub versions: i64,
    pub parsed_manifests: i64,
    pub unavailable_manifests: i64,
    pub unparsed_manifests: i64,
    pub caught_up: bool,
    pub indexed_through: Option<Timestamp>,
    pub last_index_poll_at: Option<Timestamp>,
    pub last_manifest_at: Option<Timestamp>,
}

pub async fn catalog() -> Result<Catalog> {
    db::query!(
        "SELECT modules, versions, parsed_manifests, unavailable_manifests, unparsed_manifests, caught_up,
                cursor::timestamptz AS indexed_through, last_index_poll_at, last_manifest_at FROM go_registry.sync_state"
    )
    .select_one_as().await?
    .ok_or_else(|| laravel::Error::msg("Missing Go catalog state"))
}
mod status;
