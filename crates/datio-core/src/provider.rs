use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;
use laravel::url;
use laravel::view::View;

use crate::api;

pub struct DatioCoreProvider;

impl ServiceProvider for DatioCoreProvider {
    fn register(&self, app: &mut Registrar) {
        app.views()
            .namespace("datio-core", laravel::embed!("resources/views"));
        app.routing()
            .assets("datio-webshell", laravel::embed!("shell/dist"));
        app.routing().web(|route| {
            route.get("/", show);
            route.fallback(show);
        });
        app.routing().api(|route| {
            route.get("/status", api::status);
            route.get("/sources", api::sources);
            route.get("/sources/{source}", api::source);
            route.get("/queues", api::queues);
        });
    }
}

pub async fn show() -> View {
    view(
        "datio-core::app",
        data! {
            asset_css => url::vendor_asset("datio-webshell", "style.css"),
            asset_js => url::vendor_asset("datio-webshell", "app.js"),
        },
    )
}
