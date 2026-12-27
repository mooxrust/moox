use laravel::prelude::*;
use laravel::url;
use laravel::view::View;
use moox_components::relative_vendor_asset;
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
            asset_css => vendor("moox-webshell", "style.css"),
            asset_js => vendor("moox-webshell", "app.js"),
            admin_css => vendor("moox-admin", "style.css"),
            admin_js => vendor("moox-admin", "app.js"),
            react_js => vendor("moox-admin", "react.js"),
            jsx_runtime_js => vendor("moox-admin", "jsx-runtime.js"),
            react_dom_js => vendor("moox-admin", "react-dom.js"),
            react_dom_client_js => vendor("moox-admin", "react-dom-client.js"),
            variables_css => "/admin/components/variables.css",
            theme_css => "/admin/components/theme.css",
        },
    )
}

pub async fn status() -> Json<Status> {
    Json(Status {
        name: "moox-test",
        status: "ok",
    })
}

fn vendor(namespace: &str, path: &str) -> String {
    relative_vendor_asset(&url::vendor_asset(namespace, path))
}
