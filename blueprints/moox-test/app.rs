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
            providers.add(moox_core::CoreProvider);
            providers.add(moox_api::ApiProvider);
            providers.add(moox_tenancy::TenancyProvider);
            providers.add(moox_admin::AdminProvider);
            providers.add(moox_web::WebProvider);
            providers.add(moox_test_crate::MooxTestServiceProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<moox_tenancy::Users>();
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
