use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Host, ServiceProvider};
use laravel::time::ToSpan;

use crate::config::Settings;
use crate::{api, page, recorder, tick};

laravel::db::migrations!(fn migrations = "database/migrations");

pub struct JobsProvider;

impl ServiceProvider for JobsProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        app.singleton(async |_| Ok(recorder::Recorder::new()));
        app.ticks()
            .every(2.seconds(), recorder::flush)
            .name("moox-jobs:flush")
            .run_on_shutdown();
        app.ticks()
            .every(15.seconds(), recorder::heartbeat)
            .name("moox-jobs:heartbeat")
            .immediately()
            .when(Host::is_worker);
        app.schedule().command("moox-jobs:prune").hourly();
        app.routing()
            .assets("moox-jobs", laravel::embed!("admin/dist"));
        app.routing().web(|route| {
            route.get("/jobs", page::show);
        });
        app.routing().api(|route| {
            route.get("/jobs", api::overview);
            route.get("/jobs/snapshot", api::snapshot);
            route.get("/jobs/stream", api::stream);
            route.get("/jobs/failed", api::failed);
            route.post("/jobs/failed/retry-all", api::retry_all);
            route.post("/jobs/failed/{id}/retry", api::retry);
            route.post("/jobs/failed/{id}/forget", api::forget);
            route.post("/jobs/queues/pause", api::pause);
            route.post("/jobs/queues/continue", api::resume);
            route.post("/jobs/restart", api::restart);
        });
        if app.config().section::<Settings>().tick_enabled {
            app.routing().web(|route| {
                route.get("/queue/work", tick::work);
            });
        }
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.config().section::<Settings>().validate()
    }
}
