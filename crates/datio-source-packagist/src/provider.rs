use crate::client::Packagist;
use laravel::time::ToSpan;
use laravel::{
    config::{Config, Env, Section},
    container::{Container, Registrar},
    foundation::ServiceProvider,
};

#[derive(Clone, Section)]
pub struct Settings {
    #[env("PACKAGIST_ENABLED", default = true)]
    pub enabled: bool,
    #[env("PACKAGIST_USERNAME", default = "")]
    pub username: String,
    #[env("PACKAGIST_API_KEY", default = "")]
    pub key: String,
    #[env(
        "PACKAGIST_USER_AGENT",
        default = "Datio Worker/1.0 (https://datio.one; mailto=worker@datio.one)"
    )]
    pub agent: String,
    #[env("PACKAGIST_TIMEOUT_SECONDS", default = 30)]
    pub timeout: u32,
}
impl Settings {
    pub fn validate(&self) -> laravel::Result<()> {
        if self.timeout == 0
            || self.username.is_empty() != self.key.is_empty()
            || [&self.agent, &self.username, &self.key]
                .iter()
                .any(|s| s.bytes().any(|b| !(32..127).contains(&b)))
            || !self.contact()
        {
            return Err(laravel::Error::msg(
                "Invalid Packagist environment settings",
            ));
        }
        Ok(())
    }
    pub fn contact(&self) -> bool {
        self.agent
            .split_once("mailto=")
            .and_then(|(_, v)| v.trim_end_matches(')').split_once('@'))
            .is_some_and(|(local, domain)| {
                !local.is_empty()
                    && domain.split('.').count() > 1
                    && domain.split('.').all(|s| {
                        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    })
                    && !local.contains([' ', '@'])
                    && !matches!(
                        domain.to_lowercase().as_str(),
                        "example.com" | "example.org" | "example.net"
                    )
                    && !domain.ends_with(".test")
                    && !domain.ends_with(".invalid")
            })
    }
}
pub struct PackagistProvider;

laravel::db::migrations!(fn migrations = "database/migrations");
impl ServiceProvider for PackagistProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        crate::status::register(config);
    }
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        let settings = app.config().section::<Settings>();
        if settings.enabled && settings.contact() {
            let local = app.config().app.env.is_local();
            app.ticks()
                .every(30.seconds(), crate::jobs::dispatch_locally)
                .name("packagist:dispatch")
                .when(move |host| local && host.is_worker())
                .immediately();
            if !local {
                app.schedule()
                    .job(crate::jobs::QueuePackageRefresh)
                    .every_minute()
                    .on_one_runner();
                app.schedule()
                    .command("packagist:sync")
                    .every_minute()
                    .when(|| async { Ok(crate::commands::due(10, 3)) });
                app.schedule()
                    .command("packagist:statistics")
                    .every_minute()
                    .when(|| async { Ok(crate::commands::due(24 * 60, 7)) });
                app.schedule()
                    .command("packagist:advisories")
                    .every_minute()
                    .when(|| async { Ok(crate::commands::due(60, 11)) });
                app.schedule()
                    .command("packagist:popular")
                    .every_minute()
                    .when(|| async { Ok(crate::commands::due(24 * 60, 17)) });
                app.schedule()
                    .command("packagist:dependents")
                    .every_minute()
                    .when(|| async { Ok(crate::commands::due(24 * 60, 23)) });
                app.schedule()
                    .job(crate::jobs::HarvestRepositories)
                    .every_minute()
                    .on_one_runner();
                app.schedule()
                    .job(crate::jobs::HarvestLaravelRepositories)
                    .every_minute()
                    .on_one_runner();
            }
        }
        app.singleton(async |app| Packagist::new(app.config().section::<Settings>().clone()));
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
            .initialize("SET search_path TO public,packagist");
    }
}
