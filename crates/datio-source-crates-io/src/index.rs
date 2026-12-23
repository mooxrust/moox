use laravel::http::client;
use laravel::time::ToSpan;
use laravel::{Error, Result, db};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Settings;

#[derive(Deserialize)]
pub(crate) struct IndexLine {
    vers: String,
    deps: Vec<IndexDep>,
    yanked: bool,
}

#[derive(Deserialize)]
struct IndexDep {
    name: String,
    req: String,
    features: Vec<String>,
    optional: bool,
    default_features: bool,
    target: Option<String>,
    kind: Option<String>,
    package: Option<String>,
}

pub(crate) fn sparse_path(name: &str) -> Result<String> {
    let name = name.to_ascii_lowercase();
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    {
        return Err(Error::msg("Invalid crates.io crate name"));
    }
    Ok(match name.len() {
        1 => format!("1/{name}"),
        2 => format!("2/{name}"),
        3 => format!("3/{}/{name}", &name[..1]),
        _ => format!("{}/{}/{name}", &name[..2], &name[2..4]),
    })
}

pub(crate) async fn sparse_versions(name: &str) -> Result<Option<Vec<IndexLine>>> {
    let config = laravel::config();
    let settings = config.section::<Settings>();
    let path = sparse_path(name)?;
    let response = client::Client::new()
        .user_agent(&settings.agent)
        .timeout(20.seconds())
        .get(format!("https://index.crates.io/{path}"))
        .await?;
    if response.status().as_u16() == 404 {
        return Ok(None);
    }
    let response = response.ensure_successful()?;
    let body = response.text();
    let mut versions = Vec::new();
    for line in body.lines().filter(|line| !line.is_empty()) {
        versions.push(serde_json::from_str(line).map_err(|error| {
            Error::msg(format!("Invalid sparse index line for {name}: {error}"))
        })?);
    }
    Ok(Some(versions))
}

pub(crate) async fn apply_sparse(name: &str) -> Result<bool> {
    let Some(lines) = sparse_versions(name).await? else {
        let now = laravel::now().timestamp();
        db::query!(
            "UPDATE crates_io.crates SET removed_at = coalesce(removed_at, {now})
             WHERE lower(replace(name, '-', '_')) = lower(replace({name}, '-', '_'))"
        )
        .statement()
        .await?;
        return Ok(false);
    };
    let crate_id: Option<i32> = db::query!(
        "SELECT id FROM crates_io.crates WHERE lower(replace(name, '-', '_')) = lower(replace({name}, '-', '_'))"
    )
    .scalar()
    .await?;
    let Some(crate_id) = crate_id else {
        return Ok(true);
    };
    for line in lines {
        db::query!(
            "UPDATE crates_io.versions SET yanked={line.yanked}, pending_details=false
             WHERE crate_id={crate_id} AND num={line.vers}"
        )
        .statement()
        .await?;
        let version_id: Option<i32> = db::query!(
            "SELECT id FROM crates_io.versions WHERE crate_id={crate_id} AND num={line.vers}"
        )
        .scalar()
        .await?;
        let Some(version_id) = version_id else {
            continue;
        };
        let mut deps = Vec::new();
        for dep in line.deps {
            let id: i32 = db::query!("SELECT nextval('crates_io.local_id')::integer")
                .scalar()
                .await?
                .ok_or_else(|| Error::msg("Missing crates.io local dependency id"))?;
            deps.push(json!({
                "id": id,
                "crate_id": dep.package.unwrap_or(dep.name),
                "req": dep.req,
                "optional": dep.optional,
                "default_features": dep.default_features,
                "features": dep.features,
                "target": dep.target,
                "kind": dep.kind.unwrap_or_else(|| "normal".into()),
                "explicit_name": Value::Null
            }));
        }
        crate::refresh::store_index_dependencies(version_id, Value::Array(deps)).await?;
    }
    Ok(true)
}

pub(crate) fn index_dir() -> PathBuf {
    storage_dir("crates-io-index")
}

pub(crate) fn ensure_clone() -> Result<PathBuf> {
    let dir = index_dir();
    if dir.join(".git").exists() {
        let status = Command::new("git")
            .args([
                "-C",
                dir.to_str().unwrap_or("."),
                "fetch",
                "--quiet",
                "origin",
            ])
            .status()
            .map_err(|error| Error::msg(format!("Could not fetch the crates.io index: {error}")))?;
        if !status.success() {
            return Err(Error::msg("Fetching the crates.io Git index failed"));
        }
        checkout_master(&dir)?;
        return Ok(dir);
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            Error::msg(format!(
                "Could not create the crates.io index directory: {error}"
            ))
        })?;
    }
    let status = Command::new("git")
        .args([
            "clone",
            "--quiet",
            "https://github.com/rust-lang/crates.io-index",
            dir.to_str().unwrap_or("storage/crates-io-index"),
        ])
        .status()
        .map_err(|error| Error::msg(format!("Could not clone the crates.io index: {error}")))?;
    if !status.success() {
        return Err(Error::msg("Cloning the crates.io Git index failed"));
    }
    checkout_master(&dir)?;
    Ok(dir)
}

fn checkout_master(dir: &Path) -> Result<()> {
    if git_output(dir, &["rev-parse", "--verify", "HEAD"]).is_ok() {
        return Ok(());
    }
    let status = Command::new("git")
        .args([
            "-C",
            dir.to_str().unwrap_or("."),
            "checkout",
            "-B",
            "master",
            "origin/master",
        ])
        .status()
        .map_err(|error| Error::msg(format!("Could not check out the crates.io index: {error}")))?;
    if !status.success() {
        return Err(Error::msg("Checking out the crates.io Git index failed"));
    }
    Ok(())
}

pub(crate) fn changed_crates(dir: &Path, cursor: Option<&str>) -> Result<(String, Vec<String>)> {
    let head = git_output(dir, &["rev-parse", "HEAD"])?;
    let range = match cursor {
        Some(cursor) if cursor == head => return Ok((head, Vec::new())),
        Some(cursor) if commit_exists(dir, cursor) => format!("{cursor}..HEAD"),
        Some(_) => {
            let archive = archive_dir();
            if !archive.join(".git").exists() {
                let _ = Command::new("git")
                    .args([
                        "clone",
                        "--quiet",
                        "https://github.com/rust-lang/crates.io-index-archive",
                        archive
                            .to_str()
                            .unwrap_or("storage/crates-io-index-archive"),
                    ])
                    .status();
            }
            "HEAD~50..HEAD".into()
        }
        None => "HEAD~20..HEAD".into(),
    };
    let names = git_output(dir, &["log", "--name-only", "--pretty=format:", &range])?;
    let mut crates = Vec::new();
    for line in names.lines() {
        let line = line.trim();
        if line.is_empty() || line == "config.json" {
            continue;
        }
        if let Some(name) = line.rsplit('/').next()
            && !crates.iter().any(|existing| existing == name)
        {
            crates.push(name.to_owned());
        }
    }
    Ok((head, crates))
}

fn archive_dir() -> PathBuf {
    storage_dir("crates-io-index-archive")
}

fn storage_dir(name: &str) -> PathBuf {
    laravel::config().app.storage_path(name)
}

fn commit_exists(dir: &Path, commit: &str) -> bool {
    Command::new("git")
        .args(["-C", dir.to_str().unwrap_or("."), "cat-file", "-e", commit])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn git_output(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|error| Error::msg(format!("Git index command failed: {error}")))?;
    if !output.status.success() {
        return Err(Error::msg("Git index command failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
