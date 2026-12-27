use laravel::prelude::*;
use laravel::view::View;
use moox_components::{Side, preview_cell};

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

pub async fn show(Query(query): Query<ThemeQuery>) -> View {
    let primary = query.primary.unwrap_or_default();
    view(
        "moox-web::page",
        data! {
            asset_css => "/vendor/moox-web/style.css",
            asset_js => "/vendor/moox-web/app.js",
            variables_css => "/site/variables.css",
            theme_css => theme_href("/site/theme.css", &primary),
        },
    )
}

pub async fn preview(Query(query): Query<PreviewQuery>) -> impl IntoResponse {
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
            asset_css => "/vendor/moox-web/style.css",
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
    (
        [("content-type", "text/css; charset=utf-8")],
        moox_components::VARIABLES_CSS,
    )
}

pub async fn theme(Query(query): Query<ThemeQuery>) -> impl IntoResponse {
    let body = match query.primary.as_deref().and_then(safe_color) {
        Some(primary) => format!(":root,.dark{{--primary:{primary};}}\n"),
        None => String::from(":root,.dark{}\n"),
    };
    ([("content-type", "text/css; charset=utf-8")], body)
}

fn theme_href(path: &str, primary: &str) -> String {
    if primary.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?primary={}", encode_query(primary))
    }
}

fn encode_query(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn safe_color(value: &str) -> Option<&str> {
    let valid = !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, '#' | '(' | ')' | '.' | '%' | ',' | ' ' | '-')
        });
    valid.then_some(value)
}
