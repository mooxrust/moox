use laravel::prelude::*;
use laravel::url;
use moox_components::{
    FONT_MEDIUM, FONT_REGULAR, Side, encode_query, preview_cell, preview_cells,
    relative_vendor_asset, theme_css, variables_css_for,
};
use serde::Serialize;

#[laravel::query]
pub struct ThemeQuery {
    pub primary: Option<String>,
}

#[laravel::query]
pub struct PreviewQuery {
    pub name: Option<String>,
    pub variant: Option<String>,
    pub state: Option<String>,
    pub theme: Option<String>,
    pub primary: Option<String>,
}

#[laravel::query]
pub struct CompareQuery {
    pub theme: Option<String>,
    pub overlay: Option<String>,
    pub primary: Option<String>,
}

#[derive(Serialize)]
struct CompareCell {
    label: String,
    admin_src: String,
    web_src: String,
}

pub async fn overview(Query(query): Query<ThemeQuery>) -> impl IntoResponse {
    if !catalog_open() {
        return laravel::abort(404).into_response();
    }
    let primary = query.primary.unwrap_or_default();
    view(
        "moox-admin::overview",
        data! {
            asset_css => vendor("moox-admin", "style.css"),
            asset_js => vendor("moox-admin", "app.js"),
            react_js => vendor("moox-admin", "react.js"),
            jsx_runtime_js => vendor("moox-admin", "jsx-runtime.js"),
            react_dom_js => vendor("moox-admin", "react-dom.js"),
            react_dom_client_js => vendor("moox-admin", "react-dom-client.js"),
            variables_css => "/admin/components/variables.css",
            theme_css => theme_href("/admin/components/theme.css", &primary),
        },
    )
    .into_response()
}

pub async fn preview(Query(query): Query<PreviewQuery>) -> impl IntoResponse {
    if !catalog_open() {
        return laravel::abort(404).into_response();
    }
    let name = query.name.unwrap_or_default();
    let variant = query.variant.unwrap_or_else(|| "default".to_owned());
    let state = query.state.unwrap_or_else(|| "default".to_owned());
    let theme = normalize_theme(query.theme.as_deref());
    let primary = query.primary.unwrap_or_default();
    if preview_cell(&name, &variant, &state, Side::Admin).is_none() {
        return (
            [("content-type", "text/plain; charset=utf-8")],
            "Unknown preview",
        )
            .into_response();
    }
    view(
        "moox-admin::preview",
        data! {
            asset_css => vendor("moox-admin", "style.css"),
            asset_js => vendor("moox-admin", "app.js"),
            react_js => vendor("moox-admin", "react.js"),
            jsx_runtime_js => vendor("moox-admin", "jsx-runtime.js"),
            react_dom_js => vendor("moox-admin", "react-dom.js"),
            react_dom_client_js => vendor("moox-admin", "react-dom-client.js"),
            variables_css => "/admin/components/variables.css",
            theme_css => theme_href("/admin/components/theme.css", &primary),
            dark => theme == "dark",
        },
    )
    .into_response()
}

pub async fn compare(Query(query): Query<CompareQuery>) -> impl IntoResponse {
    if !catalog_open() {
        return laravel::abort(404).into_response();
    }
    let theme = normalize_theme(query.theme.as_deref());
    let overlay = normalize_overlay(query.overlay.as_deref());
    let primary = query.primary.unwrap_or_default();
    let cells = preview_cells()
        .into_iter()
        .map(|cell| CompareCell {
            label: format!("{} {} {}", cell.name, cell.variant, cell.state),
            admin_src: preview_src(
                "/admin/components/preview",
                cell.name,
                cell.variant,
                cell.state,
                theme,
                &primary,
            ),
            web_src: if preview_cell(cell.name, cell.variant, cell.state, Side::Web).is_some() {
                preview_src(
                    "/site/preview",
                    cell.name,
                    cell.variant,
                    cell.state,
                    theme,
                    &primary,
                )
            } else {
                String::new()
            },
        })
        .collect::<Vec<_>>();
    view(
        "moox-admin::compare",
        data! {
            asset_css => vendor("moox-admin", "style.css"),
            variables_css => "/admin/components/variables.css",
            theme_css => theme_href("/admin/components/theme.css", &primary),
            dark => theme == "dark",
            difference => overlay == "difference",
            theme_href => compare_href(toggle_theme(theme), overlay, &primary),
            theme_label => if theme == "dark" { "Light" } else { "Dark" },
            overlay_href => compare_href(theme, toggle_overlay(overlay), &primary),
            overlay_label => if overlay == "difference" { "Onion" } else { "Difference" },
            cells => cells,
        },
    )
    .into_response()
}

pub async fn variables() -> impl IntoResponse {
    css_response(variables_css_for("/admin/components"))
}

pub async fn theme(Query(query): Query<ThemeQuery>) -> impl IntoResponse {
    css_response(theme_css(query.primary.as_deref()))
}

pub async fn font_regular() -> impl IntoResponse {
    font_response(FONT_REGULAR)
}

pub async fn font_medium() -> impl IntoResponse {
    font_response(FONT_MEDIUM)
}

fn catalog_open() -> bool {
    let env = &laravel::config().app.env;
    env.is_local() || *env == laravel::config::app::Environment::Testing
}

fn vendor(namespace: &str, path: &str) -> String {
    relative_vendor_asset(&url::vendor_asset(namespace, path))
}

fn css_response(body: String) -> impl IntoResponse {
    (
        [
            ("content-type", "text/css; charset=utf-8"),
            ("cache-control", "no-store"),
        ],
        body,
    )
}

fn font_response(body: &'static [u8]) -> impl IntoResponse {
    (
        [
            ("content-type", "font/woff2"),
            ("cache-control", "no-cache"),
        ],
        body,
    )
}

fn preview_src(
    path: &str,
    name: &str,
    variant: &str,
    state: &str,
    theme: &str,
    primary: &str,
) -> String {
    let mut href = format!(
        "{path}?name={}&variant={}&state={}&theme={}",
        encode_query(name),
        encode_query(variant),
        encode_query(state),
        encode_query(theme)
    );
    if !primary.is_empty() {
        href.push_str("&primary=");
        href.push_str(&encode_query(primary));
    }
    href
}

fn compare_href(theme: &str, overlay: &str, primary: &str) -> String {
    let mut href = format!(
        "/admin/components/compare?theme={}&overlay={}",
        encode_query(theme),
        encode_query(overlay)
    );
    if !primary.is_empty() {
        href.push_str("&primary=");
        href.push_str(&encode_query(primary));
    }
    href
}

fn theme_href(path: &str, primary: &str) -> String {
    if primary.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?primary={}", encode_query(primary))
    }
}

fn normalize_theme(theme: Option<&str>) -> &'static str {
    match theme {
        Some("dark") => "dark",
        _ => "light",
    }
}

fn normalize_overlay(overlay: Option<&str>) -> &'static str {
    match overlay {
        Some("difference") => "difference",
        _ => "onion",
    }
}

fn toggle_theme(theme: &str) -> &'static str {
    if theme == "dark" { "light" } else { "dark" }
}

fn toggle_overlay(overlay: &str) -> &'static str {
    if overlay == "difference" {
        "onion"
    } else {
        "difference"
    }
}
