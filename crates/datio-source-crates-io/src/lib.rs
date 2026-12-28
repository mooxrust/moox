mod api;
pub mod archives;
mod dump;
mod index;
pub mod jobs;
mod nul;
mod refresh;
mod status;

use datio_sync::{Mode, Phase, Progress, derive};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::time::ToSpan;
use laravel::{Result, db};

pub struct CratesIoProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

#[derive(Section)]
pub struct Settings {
    #[env("CRATES_IO_ENABLED", default = true)]
    pub enabled: bool,
    #[env(
        "CRATES_IO_USER_AGENT",
        default = "Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)"
    )]
    pub agent: String,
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
    Ok(Some(Phase::Details))
}

async fn progress() -> Result<Progress> {
    let dump = db::query!("SELECT EXISTS (SELECT 1 FROM crates_io.dump_import)")
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
    let changes = db::query!(
        "SELECT least(coalesce(s.finished_at, d.snapshot_at),
                      (SELECT min(requested_at) FROM crates_io.pending_crates
                       WHERE processed_at IS NULL OR processed_at < requested_at))
         FROM crates_io.dump_import d LEFT JOIN crates_io.sync_state s ON s.name='changes'"
    )
    .scalar::<laravel::time::Timestamp>()
    .await?;
    let archive_done = db::query!(
        "SELECT EXISTS (SELECT 1 FROM crates_io.sync_state WHERE name = 'download-archive' AND through_at <= '2014-11-11')"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    let lag_minutes =
        changes.map(|time| (laravel::now().timestamp().as_second() - time.as_second()) / 60);
    let dump_running = db::default_connection()?
        .query(
            "SELECT EXISTS (
                SELECT 1 FROM jobs
                WHERE queue = 'crates-io'
                  AND reserved_at IS NOT NULL
                  AND payload LIKE '%ImportDump%'
             ) OR EXISTS (
                SELECT 1 FROM pg_locks
                WHERE locktype = 'advisory' AND classid = 1940317 AND objid = 1 AND granted
             )",
        )
        .scalar::<bool>()
        .await
        .ok()
        .flatten()
        .unwrap_or(false);
    Ok(Progress {
        index_complete: dump,
        details_complete: dump,
        history_complete: archive_done,
        dump_running,
        lag_minutes,
        backlog_after_minutes: 60,
    })
}

impl Settings {
    pub fn configured(&self) -> bool {
        self.agent
            .split_once("mailto:")
            .and_then(|(_, address)| address.trim_end_matches(')').split_once('@'))
            .is_some_and(|(local, domain)| {
                !local.is_empty()
                    && !local.contains(char::is_whitespace)
                    && domain
                        .split_once('.')
                        .is_some_and(|(name, suffix)| !name.is_empty() && !suffix.is_empty())
                    && !domain.contains([' ', '@'])
                    && !domain.ends_with(".test")
                    && !domain.ends_with(".invalid")
                    && !matches!(domain, "example.com" | "example.net" | "example.org")
            })
    }
}

impl ServiceProvider for CratesIoProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        status::register(config);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        let settings = app.config().section::<Settings>();
        if !settings.enabled || !settings.configured() {
            return;
        }
        let local = app.config().app.env.is_local();
        app.ticks()
            .every(30.seconds(), jobs::dispatch_locally)
            .name("crates-io:dispatch")
            .when(move |host| local && host.is_worker())
            .immediately();
        if !local {
            app.schedule()
                .job(dump::ImportDump)
                .daily_at(format!("{:02}:00", dump::IMPORT_HOUR_UTC))
                .on_one_runner();
            app.schedule()
                .job(jobs::DiscoverChanges)
                .every_five_minutes()
                .on_one_runner();
            app.schedule()
                .job(jobs::RefreshCrates)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::RefreshVersions)
                .every_minute()
                .on_one_runner();
            app.schedule()
                .job(jobs::RefreshRegistry)
                .hourly()
                .on_one_runner();
            app.schedule()
                .job(archives::RefreshDownloadArchive)
                .hourly()
                .on_one_runner();
            app.schedule()
                .job(jobs::HarvestRepositories)
                .every_minute()
                .on_one_runner();
        }
    }
}
