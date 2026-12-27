use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::page;

pub struct AdminProvider;

impl ServiceProvider for AdminProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views()
            .namespace("moox-admin", laravel::embed!("resources/views"));
        app.routing()
            .assets("moox-admin", laravel::embed!("admin/dist"));
        app.routing().web(|route| {
            route.get("/admin/components", page::overview);
            route.get("/admin/components/compare", page::compare);
            route.get("/admin/components/preview", page::preview);
            route.get("/admin/components/theme.css", page::theme);
            route.get("/admin/components/variables.css", page::variables);
            route.get(
                "/admin/components/fonts/ibm-plex-sans-400.woff2",
                page::font_regular,
            );
            route.get(
                "/admin/components/fonts/ibm-plex-sans-500.woff2",
                page::font_medium,
            );
        });
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        Ok(())
    }
}
