use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(moox_jobs::JobsProvider);
            providers.add(moox_schedule::ScheduleProvider);
            providers.add(moox_core::CoreProvider);
            providers.add(moox_tenancy::TenancyProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<moox_tenancy::Users>();
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
