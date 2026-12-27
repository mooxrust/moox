use std::{fs, path::Path};

use crate::VARIABLES_CSS;

const LIGHT_FOREGROUND: &str = "oklch(0.985 0 0)";
const DARK_FOREGROUND: &str = "oklch(0.21 0.006 285.885)";

pub fn live_variables_css() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/variables.css");
    fs::read_to_string(path).unwrap_or_else(|_| VARIABLES_CSS.to_owned())
}

pub fn variables_css_for(prefix: &str) -> String {
    live_variables_css().replace("./fonts/", &format!("{prefix}/fonts/"))
}

pub fn theme_css(primary: Option<&str>) -> String {
    match primary.and_then(safe_color) {
        Some(primary) => {
            let foreground = primary_foreground(primary);
            format!(":root,.dark{{--primary:{primary};--primary-foreground:{foreground};}}\n")
        }
        None => String::from(":root,.dark{}\n"),
    }
}

pub fn encode_query(value: &str) -> String {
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

pub fn safe_color(value: &str) -> Option<&str> {
    let valid = !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, '#' | '(' | ')' | '.' | '%' | ',' | ' ' | '-')
        });
    valid.then_some(value)
}

pub fn relative_vendor_asset(url: &str) -> String {
    url.find("/vendor/")
        .map(|index| url[index..].to_owned())
        .unwrap_or_else(|| url.to_owned())
}

fn primary_foreground(primary: &str) -> &'static str {
    let Some(rgb) = parse_color(primary) else {
        return LIGHT_FOREGROUND;
    };
    let light = contrast(rgb, (0.985, 0.985, 0.985));
    let dark = contrast(rgb, (0.145, 0.145, 0.155));
    if dark > light {
        DARK_FOREGROUND
    } else {
        LIGHT_FOREGROUND
    }
}

fn parse_color(value: &str) -> Option<(f64, f64, f64)> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        return parse_hex(hex);
    }
    if let Some(inner) = value
        .strip_prefix("rgb(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_rgb(inner);
    }
    if let Some(inner) = value
        .strip_prefix("oklch(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklch(inner);
    }
    None
}

fn parse_hex(hex: &str) -> Option<(f64, f64, f64)> {
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            Some(rgb_u8(r, g, b))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(rgb_u8(r, g, b))
        }
        _ => None,
    }
}

fn parse_rgb(inner: &str) -> Option<(f64, f64, f64)> {
    let parts = inner
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if parts.len() < 3 {
        return None;
    }
    Some((
        parse_channel(parts[0])?,
        parse_channel(parts[1])?,
        parse_channel(parts[2])?,
    ))
}

fn parse_channel(value: &str) -> Option<f64> {
    if let Some(percent) = value.strip_suffix('%') {
        return percent.parse::<f64>().ok().map(|channel| channel / 100.0);
    }
    value.parse::<f64>().ok().map(|channel| channel / 255.0)
}

fn parse_oklch(inner: &str) -> Option<(f64, f64, f64)> {
    let parts = inner
        .split(|ch: char| ch == ',' || ch.is_whitespace() || ch == '/')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if parts.len() < 3 {
        return None;
    }
    let lightness = parse_oklch_lightness(parts[0])?;
    let chroma = parts[1].parse::<f64>().ok()?;
    let hue = parts[2].parse::<f64>().ok()?;
    Some(oklch_to_srgb(lightness, chroma, hue))
}

fn parse_oklch_lightness(value: &str) -> Option<f64> {
    if let Some(percent) = value.strip_suffix('%') {
        return percent.parse::<f64>().ok().map(|channel| channel / 100.0);
    }
    value.parse::<f64>().ok()
}

fn oklch_to_srgb(lightness: f64, chroma: f64, hue: f64) -> (f64, f64, f64) {
    let hue = hue.to_radians();
    let a = chroma * hue.cos();
    let b = chroma * hue.sin();
    let l_ = lightness + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = lightness - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = lightness - 0.0894841775 * a - 1.2914855480 * b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let b = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;
    (srgb_encode(r), srgb_encode(g), srgb_encode(b))
}

fn srgb_encode(channel: f64) -> f64 {
    let channel = channel.clamp(0.0, 1.0);
    if channel <= 0.0031308 {
        12.92 * channel
    } else {
        1.055 * channel.powf(1.0 / 2.4) - 0.055
    }
}

fn rgb_u8(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    (
        f64::from(r) / 255.0,
        f64::from(g) / 255.0,
        f64::from(b) / 255.0,
    )
}

fn contrast(left: (f64, f64, f64), right: (f64, f64, f64)) -> f64 {
    let lighter = relative_luminance(left).max(relative_luminance(right));
    let darker = relative_luminance(left).min(relative_luminance(right));
    (lighter + 0.05) / (darker + 0.05)
}

fn relative_luminance(rgb: (f64, f64, f64)) -> f64 {
    0.2126 * linear(rgb.0) + 0.7152 * linear(rgb.1) + 0.0722 * linear(rgb.2)
}

fn linear(channel: f64) -> f64 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::{safe_color, theme_css};

    #[test]
    fn theme_override_sets_contrasting_foreground() {
        let css = theme_css(Some("#ff00aa"));
        assert!(css.contains("--primary:#ff00aa"));
        assert!(css.contains("--primary-foreground:"));
        assert!(safe_color("red; background:url(x)").is_none());
        assert_eq!(theme_css(Some("red;}")), ":root,.dark{}\n");
    }
}
