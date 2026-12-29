use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Host, ServiceProvider};
use laravel::time::ToSpan;

use crate::config::Settings;
use crate::{api, failures, page, recorder, status, tick};

laravel::db::migrations!(fn migrations = "database/migrations");

pub struct JobsProvider;

impl ServiceProvider for JobsProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        config.cors.paths.clear();
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        app.singleton(async |_| Ok(recorder::Recorder::new()));
        app.singleton(async |_| Ok(crate::metrics::Sampler::default()));
        app.singleton(async |_| Ok(status::Feed::default()));
        app.singleton(async |_| Ok(api::HistoryCache::default()));
        app.ticks()
            .every(2.seconds(), recorder::flush)
            .name("moox-jobs:flush")
            .immediately()
            .when(|host| host.is_server() || host.is_worker())
            .run_on_shutdown();
        app.ticks()
            .every(15.seconds(), recorder::heartbeat)
            .name("moox-jobs:heartbeat")
            .immediately()
            .when(Host::is_worker);
        app.ticks()
            .every(2.seconds(), status::sample)
            .name("moox-jobs:sample")
            .immediately()
            .when(Host::is_server);
        app.schedule().command("moox-jobs:prune").hourly();
        app.routing()
            .assets("moox-jobs", laravel::embed!("admin/dist"));
        app.routing().web(|route| {
            route.get("/jobs", page::show);
            route.get("/api/jobs", api::overview);
            route.get("/api/jobs/snapshot", api::snapshot);
            route.get("/api/jobs/stream", api::stream);
            route.get("/api/jobs/history", api::history);
            route.get("/api/jobs/classes", api::classes);
            route.get("/api/jobs/runs", api::runs);
            route.get("/api/jobs/failed", failures::list);
            route.get("/api/jobs/failed/{id}", failures::detail);
            route.post("/api/jobs/failed/retry-all", failures::retry_all);
            route.post("/api/jobs/failed/{id}/retry", failures::retry);
            route.post("/api/jobs/groups/{id}/retry", failures::retry_group);
            route.post("/api/jobs/failed/{id}/forget", api::forget);
            route.post("/api/jobs/queues/pause", api::pause);
            route.post("/api/jobs/queues/continue", api::resume);
            route.post("/api/jobs/restart", api::restart);
            route.post("/api/jobs/profile", api::profile);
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
