use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;
use laravel::{url, view::View};

use crate::{Settings, api, jobs, sources};

pub struct DatioCoreProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

impl ServiceProvider for DatioCoreProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let config = app.config();
        config.section::<Settings>().validate(config)?;
        let mut keys = std::collections::BTreeSet::new();
        let mut ids = std::collections::BTreeSet::new();
        for driver in sources::drivers() {
            driver.definition.validate()?;
            if !keys.insert(driver.definition.key) || !ids.insert(driver.definition.id) {
                return Err(laravel::Error::msg("Duplicate Datio source registration"));
            }
        }
        if config.app.env != laravel::config::app::Environment::Testing
            && let Some(connection) = config.database.connections.get(&config.database.default)
        {
            let mut connection = connection
                .clone()
                .initialize("SET statement_timeout = '120s'")
                .acquire_timeout(30.seconds());
            connection.max_connections = 2;
            laravel::db::manager().add_connection("datio-collector", connection);
        }
        Ok(())
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        app.routing().api(|route| {
            route.get("/datio/core", api::core);
            route.get("/status", api::status);
            route.get("/sources", api::sources);
            route.get("/sources/{source}", api::source);
            route.get("/queues", api::queues);
        });
        if app.config().section::<Settings>().is_worker() {
            app.views()
                .namespace("datio-core", laravel::embed!("resources/views"));
            app.routing()
                .assets("datio-webshell", laravel::embed!("shell/dist"));
            app.routing().web(|route| {
                route.get("/", show);
                route.fallback(show);
            });
            let local = app.config().app.env.is_local();
            app.ticks()
                .every(5.minutes(), jobs::dispatch)
                .name("datio:status:dispatch")
                .when(move |host| local && host.is_worker());
            app.ticks()
                .every(1.hours(), jobs::dispatch_statistics)
                .name("datio:statistics:dispatch")
                .when(move |host| local && host.is_worker());
            if !local {
                app.schedule()
                    .command("datio:status:dispatch")
                    .every_five_minutes()
                    .on_one_runner();
                app.schedule()
                    .command("datio:statistics:dispatch")
                    .hourly()
                    .on_one_runner();
            }
        }
    }
}

pub async fn show() -> View {
    view(
        "datio-core::app",
        data! {
            asset_css => url::vendor_asset("datio-webshell", "style.css"),
            asset_js => url::vendor_asset("datio-webshell", "app.js"),
        },
    )
}
