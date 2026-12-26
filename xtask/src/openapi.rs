use anyhow::{Context, Result, bail};
use moox_api::breaking_changes;
use serde_json::Value;
use std::{fs, path::Path, process::Command};

use crate::targets;

pub fn check() -> Result<()> {
    let root = targets::root()?;
    let base = std::env::var("MOOX_OPENAPI_BASE").unwrap_or_else(|_| "origin/main".into());
    let crates = root.join("crates");
    let mut compared = 0usize;
    for entry in fs::read_dir(&crates).with_context(|| format!("read {}", crates.display()))? {
        let directory = entry?.path();
        let current_path = directory.join("openapi.json");
        if !current_path.is_file() {
            continue;
        }
        let current: Value = serde_json::from_str(&fs::read_to_string(&current_path)?)
            .with_context(|| format!("parse {}", current_path.display()))?;
        let relative = current_path
            .strip_prefix(&root)
            .unwrap_or(&current_path)
            .to_string_lossy()
            .replace('\\', "/");
        let Some(previous) = show(&root, &base, &relative)? else {
            continue;
        };
        let previous: Value =
            serde_json::from_str(&previous).with_context(|| format!("parse {base}:{relative}"))?;
        let changes = breaking_changes(&previous, &current);
        if !changes.is_empty() {
            bail!(
                "breaking OpenAPI changes in {relative}:\n{}",
                changes.join("\n")
            );
        }
        compared += 1;
    }
    if compared == 0 {
        println!("No previous OpenAPI specifications to compare.");
    }
    Ok(())
}

fn show(root: &Path, base: &str, relative: &str) -> Result<Option<String>> {
    let output = Command::new("git")
        .args(["show", &format!("{base}:{relative}")])
        .current_dir(root)
        .output()
        .with_context(|| format!("git show {base}:{relative}"))?;
    if output.status.success() {
        Ok(Some(String::from_utf8(output.stdout)?))
    } else {
        Ok(None)
    }
}
