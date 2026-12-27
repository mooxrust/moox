use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::catalog::{COMPONENTS, Side};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub package: String,
    pub component: String,
    pub path: PathBuf,
}

const ALLOWED: &[(&str, Side)] = &[("moox-admin", Side::Admin), ("moox-web", Side::Web)];

pub fn scan_packages(root: &Path) -> std::io::Result<Vec<Finding>> {
    let packages = root.join("packages");
    let mut findings = Vec::new();
    if !packages.is_dir() {
        return Ok(findings);
    }
    for entry in fs::read_dir(&packages)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(package) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        scan_dir(&path, &path, package, &mut findings)?;
    }
    let crates = root.join("crates");
    if crates.is_dir() {
        for entry in fs::read_dir(&crates)? {
            let entry = entry?;
            let path = entry.path();
            let views = path.join("resources/views");
            if !views.is_dir() {
                continue;
            }
            let Some(package) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            scan_dir(&path, &views, package, &mut findings)?;
        }
    }
    findings.sort_by(|left, right| {
        left.package
            .cmp(&right.package)
            .then(left.component.cmp(&right.component))
            .then(left.path.cmp(&right.path))
    });
    Ok(findings)
}

fn scan_dir(
    package_root: &Path,
    dir: &Path,
    package: &str,
    findings: &mut Vec<Finding>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if name == "dist" || name == "node_modules" {
                continue;
            }
            scan_dir(package_root, &path, package, findings)?;
            continue;
        }
        if !is_source(&path) {
            continue;
        }
        let relative = path
            .strip_prefix(package_root)
            .ok()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .replace('\\', "/");
        let contents = fs::read_to_string(&path)?;
        for component in COMPONENTS {
            if allowed(package, component.side) {
                continue;
            }
            if matches_component(&relative, &contents, component) {
                findings.push(Finding {
                    package: package.to_owned(),
                    component: component.name.to_owned(),
                    path: path.clone(),
                });
            }
        }
    }
    Ok(())
}

fn allowed(package: &str, side: Side) -> bool {
    ALLOWED.iter().any(|(name, allowed_side)| {
        *name == package
            && (*allowed_side == side || side == Side::Both || *allowed_side == Side::Both)
    })
}

fn matches_component(
    relative: &str,
    contents: &str,
    component: &crate::catalog::Component,
) -> bool {
    let markers = match component.side {
        Side::Admin => component.admin_markers,
        Side::Web => component.web_markers,
        Side::Both => {
            return component
                .admin_markers
                .iter()
                .chain(component.web_markers.iter())
                .any(|marker| relative.ends_with(marker) || contents.contains(marker));
        }
    };
    markers.iter().any(|marker| {
        relative.ends_with(marker) || contents.contains(marker) || class_marker(contents, marker)
    })
}

fn class_marker(contents: &str, marker: &str) -> bool {
    let Some(token) = marker
        .strip_prefix("class=\"")
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            marker
                .strip_prefix("class='")
                .and_then(|value| value.strip_suffix('\''))
        })
    else {
        return false;
    };
    class_tokens(contents).any(|class| class.split_whitespace().any(|part| part == token))
}

fn class_tokens(contents: &str) -> impl Iterator<Item = &str> {
    contents.split("class").skip(1).filter_map(|rest| {
        let rest = rest.trim_start();
        let rest = rest.strip_prefix('=')?.trim_start();
        let quote = rest.chars().next()?;
        if quote != '"' && quote != '\'' {
            return None;
        }
        let body = &rest[quote.len_utf8()..];
        let end = body.find(quote)?;
        Some(&body[..end])
    })
}

fn is_source(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("ts" | "tsx" | "js" | "jsx" | "css" | "html" | "jinja")
    )
}
