use std::sync::Arc;

use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::middleware::Throttle;

use crate::access::{Access, ClosedAccess};
use crate::http;
use crate::registry;

pub struct ApiProvider;

impl ServiceProvider for ApiProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.singleton_as(async |_| Ok(Arc::new(ClosedAccess) as Arc<dyn Access>));
        app.routing().web(|route| {
            route
                .get("/api/admin/v1/{*path}", http::dispatch)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
            route
                .post("/api/admin/v1/{*path}", http::dispatch)
                .middleware(Throttle::per_minute(60).bucket("moox-api"));
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let _ = app;
        registry::claimed_paths()?;
        crate::spec::validate_ui(&crate::ui_document())?;
        Ok(())
    }
}
