use std::sync::Arc;

use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::middleware::Throttle;

use crate::access::{Access, ClosedAccess};
use crate::http;

pub struct ApiProvider;

impl ServiceProvider for ApiProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.builder::<crate::Registry>();
        app.singleton_as(async |_| Ok(Arc::new(ClosedAccess) as Arc<dyn Access>));
        app.routing().web(|route| {
            route
                .get("/api/admin/v1/{*path}", http::dispatch)
                .middleware(crate::middleware::ExpectJson)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
            route
                .post("/api/admin/v1/{*path}", http::dispatch)
                .middleware(crate::middleware::ExpectJson)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
            route
                .put("/api/admin/v1/{*path}", http::dispatch)
                .middleware(crate::middleware::ExpectJson)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
            route
                .patch("/api/admin/v1/{*path}", http::dispatch)
                .middleware(crate::middleware::ExpectJson)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
            route
                .delete("/api/admin/v1/{*path}", http::dispatch)
                .middleware(crate::middleware::ExpectJson)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let registry = app.resolve::<crate::Registry>().await?;
        registry.claimed_paths()?;
        crate::spec::validate_ui(&crate::ui_document(&registry.definitions()))?;
        Ok(())
    }
}
