use laravel::prelude::*;
use laravel::url;
use laravel::view::View;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub name: &'static str,
    pub status: &'static str,
}

pub async fn show() -> View {
    view(
        "moox-test::app",
        data! {
            asset_css => url::vendor_asset("moox-webshell", "style.css"),
            asset_js => url::vendor_asset("moox-webshell", "app.js"),
        },
    )
}

pub async fn status() -> Json<Status> {
    Json(Status {
        name: "moox-test",
        status: "ok",
    })
}
