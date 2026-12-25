use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::{posts, status, tags};

laravel::db::migrations!(fn migrations = "database/migrations");

pub struct MooxTestServiceProvider;

impl ServiceProvider for MooxTestServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        app.views()
            .namespace("moox-test", laravel::embed!("resources/views"));
        app.routing()
            .assets("moox-webshell", laravel::embed!("shell/dist"));
        app.routing().web(|route| {
            route.get("/", status::show);
            route.fallback(status::show);
        });
        app.routing().api(|route| {
            route.get("/status", status::status);
            route.get("/posts", posts::index);
            route.get("/posts/{post}", posts::show);
            route.get("/tags", tags::index);
            route.get("/tags/{tag}", tags::show);
        });
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        moox_tenancy::register_table("posts");
        moox_tenancy::register_table("tags");
        moox_tenancy::register_table("post_tag");
        Ok(())
    }
}
