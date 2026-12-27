use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::status;

laravel::db::migrations!(fn migrations = "database/migrations");

pub struct MooxTestServiceProvider;

impl ServiceProvider for MooxTestServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        moox_tenancy::register_table("posts");
        moox_tenancy::register_table("tags");
        moox_tenancy::register_table("post_tag");
        app.migrations().add(migrations());
        app.views()
            .namespace("moox-test", laravel::embed!("resources/views"));
        app.routing()
            .assets("moox-webshell", laravel::embed!("shell/dist"));
        app.routing().web(|route| {
            route.get("/", status::show);
            route.fallback(status::show);
        });
        moox_api::register(app, crate::definition());
        app.routing().api(|route| {
            route.get("/status", status::status);
        });
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        Ok(())
    }
}
