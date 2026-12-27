use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(moox_jobs::JobsProvider);
            providers.add(moox_schedule::ScheduleProvider);
            providers.add(datio_source_repositories::RepositoriesProvider);
            providers.add(datio_source_packagist::PackagistProvider);
            providers.add(datio_source_crates_io::CratesIoProvider);
            providers.add(datio_source_go::GoProvider);
            providers.add(datio_source_npm::NpmProvider);
            providers.add(datio_source_github::GithubProvider);
            providers.add(datio_core::DatioCoreProvider);
        })
        .with_config(datio_core::testing)
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.trust_proxies(["*"]);
        })
}

pub fn create() -> Application {
    configure().create()
}
