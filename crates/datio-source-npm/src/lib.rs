pub mod jobs;
mod registry;
mod store;

use datio_sync::{Mode, Phase, Progress, derive};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::time::{Timestamp, ToSpan};
use laravel::{Result, cache, db};
use serde::{Deserialize, Serialize};

pub struct NpmProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

#[derive(Section)]
pub struct Settings {
    #[env("NPM_ENABLED", default = true)]
    pub enabled: bool,
    #[env(
        "NPM_USER_AGENT",
        default = "Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)"
    )]
    pub agent: String,
    /// Requests kept in flight. npm publishes no limit; the ceiling is the
    /// machine and its line.
    #[env("NPM_CONCURRENCY", default = 20)]
    pub concurrency: u32,
    /// Packuments per `FetchPackages` run, one minute apart. A packument
    /// averages about 9.4 KB gzipped, so 800 a minute is roughly 125 KB/s.
    #[env("NPM_PACKUMENTS_PER_JOB", default = 800)]
    pub packuments_per_job: u32,
}

impl ServiceProvider for NpmProvider {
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
            .name("npm:dispatch")
            .when(move |host| local && host.is_worker())
            .immediately();
        if !local {
            app.schedule()
                .job(jobs::DiscoverPackages)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::FetchPackages)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::RefreshDownloads)
                .every_five_minutes()
                .on_one_runner();
            app.schedule()
                .job(jobs::FetchAdvisories)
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
    let pending = db::query!(
        "SELECT EXISTS (SELECT 1 FROM npm_registry.packages WHERE NOT deleted AND details_pending)"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    let lag_minutes = catalog
        .last_poll_at
        .map(|time| (laravel::now().timestamp().as_second() - time.as_second()) / 60);
    Ok(Progress {
        index_complete: catalog.caught_up || catalog.sequence > 0,
        details_complete: catalog.caught_up && !pending,
        history_complete: catalog.packages == 0 || catalog.downloads_tracked >= catalog.packages,
        dump_running: false,
        lag_minutes,
        backlog_after_minutes: 60,
    })
}

#[derive(db::FromRow, Deserialize, Serialize)]
pub struct Catalog {
    pub packages: i64,
    pub enriched: i64,
    pub versions: i64,
    pub downloads_tracked: i64,
    pub sequence: i64,
    pub caught_up: bool,
    pub last_poll_at: Option<Timestamp>,
    pub last_details_at: Option<Timestamp>,
    pub last_downloads_at: Option<Timestamp>,
}

pub async fn catalog() -> Result<Catalog> {
    cache::remember("npm:catalog", 15.seconds(), || async {
        db::query!(
            "SELECT counts.*, state.sequence, state.caught_up, state.last_poll_at
             FROM npm_registry.sync_state state
             CROSS JOIN (
                 SELECT count(*) AS packages, count(refreshed_at) AS enriched,
                        coalesce(sum(version_count),0)::bigint AS versions, count(downloads) AS downloads_tracked,
                        max(refreshed_at) AS last_details_at, max(downloads_checked_at) AS last_downloads_at
                 FROM npm_registry.packages WHERE NOT deleted
             ) counts"
        )
        .select_one_as()
        .await?
        .ok_or_else(|| laravel::Error::msg("Missing npm catalog state"))
    })
    .await
}
mod status;
