use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::page;

pub struct WebProvider;

impl ServiceProvider for WebProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views()
            .namespace("moox-web", laravel::embed!("resources/views"));
        app.routing()
            .assets("moox-web", laravel::embed!("website/dist"));
        app.routing().web(|route| {
            route.get("/site", page::show);
            route.get("/site/preview", page::preview);
            route.get("/site/theme.css", page::theme);
            route.get("/site/variables.css", page::variables);
            route.get("/site/fonts/ibm-plex-sans-400.woff2", page::font_regular);
            route.get("/site/fonts/ibm-plex-sans-500.woff2", page::font_medium);
        });
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        Ok(())
    }
}
