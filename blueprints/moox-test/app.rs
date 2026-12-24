use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            if std::env::var("MOOX_TEST_BASELINE").as_deref() != Ok("1") {
                providers.add(moox_jobs::JobsProvider);
            }
            providers.add(moox_schedule::ScheduleProvider);
            providers.add(moox_test_crate::MooxTestServiceProvider);
        })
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
