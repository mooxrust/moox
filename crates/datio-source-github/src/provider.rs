use laravel::config::{Config, Env, Section};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::time::ToSpan;

use crate::client::Github;

#[derive(Clone, Section)]
pub struct Settings {
    #[env("GITHUB_ENABLED", default = true)]
    pub enabled: bool,
    #[env(
        "GITHUB_USER_AGENT",
        default = "Datio Worker/1.0 (https://datio.one; mailto=worker@datio.one)"
    )]
    pub agent: String,
    #[env("GITHUB_TOKEN", default = "")]
    pub token: String,
    #[env("GITHUB_TIMEOUT_SECONDS", default = 30)]
    pub timeout: u32,
    #[env("GITHUB_ORDERS_PER_JOB", default = 30)]
    pub orders_per_job: u32,
}

impl Settings {
    pub fn validate(&self) -> laravel::Result<()> {
        if self.timeout == 0 || self.orders_per_job == 0 || self.agent.trim().is_empty() {
            return Err(laravel::Error::msg("Invalid GitHub environment settings"));
        }
        Ok(())
    }
}

pub struct GithubProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

impl ServiceProvider for GithubProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        crate::status::register(config);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        let settings = app.config().section::<Settings>().clone();
        if settings.enabled {
            let local = app.config().app.env.is_local();
            app.ticks()
                .every(30.seconds(), crate::jobs::dispatch_locally)
                .name("github:dispatch")
                .when(move |host| local && host.is_worker())
                .immediately();
            if !local {
                app.schedule()
                    .job(crate::jobs::QueueFetches)
                    .every_minute()
                    .on_one_runner();
            }
        }
        app.singleton(async |app| Github::new(app.config().section::<Settings>().clone()));
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.config().section::<Settings>().validate()
    }
}

pub fn testing(config: &mut Config, _: &Env) {
    let db = &mut config.database;
    if let Some(connection) = db.connections.get_mut(&db.default) {
        *connection = connection
            .clone()
            .initialize("SET search_path TO public,repositories,github");
    }
}
