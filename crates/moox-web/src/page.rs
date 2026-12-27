use laravel::prelude::*;
use laravel::url;
use moox_components::{
    FONT_MEDIUM, FONT_REGULAR, Side, encode_query, preview_cell, relative_vendor_asset, theme_css,
    variables_css_for,
};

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

pub async fn show(Query(query): Query<ThemeQuery>) -> impl IntoResponse {
    if !catalog_open() {
        return laravel::abort(404).into_response();
    }
    let primary = query.primary.unwrap_or_default();
    view(
        "moox-web::page",
        data! {
            asset_css => relative_vendor_asset(&url::vendor_asset("moox-web", "style.css")),
            variables_css => "/site/variables.css",
            theme_css => theme_href("/site/theme.css", &primary),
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
    let theme = match query.theme.as_deref() {
        Some("dark") => "dark",
        _ => "light",
    };
    let primary = query.primary.unwrap_or_default();
    if preview_cell(&name, &variant, &state, Side::Web).is_none() {
        return (
            [("content-type", "text/plain; charset=utf-8")],
            "Unknown preview",
        )
            .into_response();
    }
    view(
        "moox-web::preview",
        data! {
            asset_css => relative_vendor_asset(&url::vendor_asset("moox-web", "style.css")),
            variables_css => "/site/variables.css",
            theme_css => theme_href("/site/theme.css", &primary),
            dark => theme == "dark",
            name => name,
            variant => variant,
            disabled => state == "disabled",
            focused => state == "focus",
        },
    )
    .into_response()
}

pub async fn variables() -> impl IntoResponse {
    css_response(variables_css_for("/site"))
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

fn theme_href(path: &str, primary: &str) -> String {
    if primary.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?primary={}", encode_query(primary))
    }
}
