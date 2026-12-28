use laravel::http::client;
use laravel::{Error, Result, db};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// A sparse index file: the fields the catalog uses, and every line as it was received.
pub(crate) struct IndexFile {
    path: String,
    lines: Vec<IndexLine>,
    raw: Value,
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

pub(crate) async fn sparse_file(client: &client::Client, name: &str) -> Result<Option<IndexFile>> {
    let path = sparse_path(name)?;
    let response = client
        .get(format!("https://index.crates.io/{path}"))
        .await?;
    if response.status().as_u16() == 404 {
        return Ok(None);
    }
    let response = response.ensure_successful()?;
    let body = response.text();
    let invalid = |error| Error::msg(format!("Invalid sparse index line for {name}: {error}"));
    let mut lines = Vec::new();
    let mut raw = Vec::new();
    for line in body.lines().filter(|line| !line.is_empty()) {
        let mut line: Value = serde_json::from_str(line).map_err(invalid)?;
        crate::nul::strip(&mut line);
        lines.push(IndexLine::deserialize(&line).map_err(invalid)?);
        raw.push(line);
    }
    Ok(Some(IndexFile {
        path,
        lines,
        raw: Value::Array(raw),
    }))
}

pub(crate) async fn apply_sparse(client: &client::Client, name: &str) -> Result<bool> {
    let Some(file) = sparse_file(client, name).await? else {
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
    db::transaction(async |_| {
        store_file(&file).await?;
        if let Some(crate_id) = crate_id {
            store_sparse(crate_id, file.lines).await?;
        }
        Ok(())
    })
    .await?;
    Ok(true)
}

pub(crate) async fn store(crate_id: i32, file: IndexFile) -> Result<()> {
    store_file(&file).await?;
    store_sparse(crate_id, file.lines).await
}

/// Keeps every index file whole, so fields the catalog does not model are never lost.
async fn store_file(file: &IndexFile) -> Result<()> {
    let IndexFile { path, raw, .. } = file;
    db::query!(
        "INSERT INTO crates_io.index_files (path, lines) VALUES ({path}, {raw})
         ON CONFLICT (path) DO UPDATE SET lines = excluded.lines, fetched_at = excluded.fetched_at"
    )
    .statement()
    .await?;
    Ok(())
}

async fn store_sparse(crate_id: i32, lines: Vec<IndexLine>) -> Result<()> {
    for line in lines {
        let version_id: Option<i32> = db::query!(
            "UPDATE crates_io.versions SET yanked={line.yanked}, pending_details=false
             WHERE crate_id={crate_id} AND num={line.vers} AND (pending_details OR yanked <> {line.yanked})
             RETURNING id"
        )
        .scalar()
        .await?;
        let Some(version_id) = version_id else {
            continue;
        };
        let mut deps = Vec::new();
        for dep in line.deps {
            let explicit_name = dep.package.as_ref().map(|_| dep.name.clone());
            deps.push(json!({
                "crate_id": dep.package.unwrap_or(dep.name),
                "req": dep.req,
                "optional": dep.optional,
                "default_features": dep.default_features,
                "features": dep.features,
                "target": dep.target,
                "kind": dep.kind.unwrap_or_else(|| "normal".into()),
                "explicit_name": explicit_name
            }));
        }
        crate::refresh::store_index_dependencies(version_id, Value::Array(deps)).await?;
    }
    Ok(())
}

pub(crate) fn index_dir() -> PathBuf {
    laravel::config().app.storage_path("crates-io-index")
}

pub(crate) fn ensure_clone(dir: &Path) -> Result<()> {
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
        return Ok(());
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
            "--no-checkout",
            "--quiet",
            "https://github.com/rust-lang/crates.io-index",
            dir.to_str().unwrap_or("storage/crates-io-index"),
        ])
        .status()
        .map_err(|error| Error::msg(format!("Could not clone the crates.io index: {error}")))?;
    if !status.success() {
        return Err(Error::msg("Cloning the crates.io Git index failed"));
    }
    Ok(())
}

pub(crate) fn changed_crates(
    dir: &Path,
    cursor: Option<&str>,
    snapshot: &str,
) -> Result<Option<(String, Vec<String>)>> {
    let head = git_output(dir, &["rev-parse", "origin/master"])?;
    if cursor == Some(&head) {
        return Ok(Some((head, Vec::new())));
    }
    let before = format!("--before={snapshot}");
    let mut baseline = match cursor {
        Some(commit) => commit.to_owned(),
        None => git_output(dir, &["rev-list", "-1", &before, &head])?,
    };
    if baseline.is_empty() || !commit_exists(dir, &baseline) {
        git_output(
            dir,
            &[
                "fetch",
                "--quiet",
                "--no-tags",
                "https://github.com/rust-lang/crates.io-index-archive",
                "+refs/heads/snapshot-*:refs/remotes/archive/snapshot-*",
            ],
        )?;
        if cursor.is_none() {
            baseline = git_output(dir, &["rev-list", "-1", &before, "--remotes=archive"])?;
        }
        if baseline.is_empty() || !commit_exists(dir, &baseline) {
            return Ok(None);
        }
    }
    // The catalog needs the final contents, including deletions, even across a squash.
    let paths = git_output(
        dir,
        &[
            "diff",
            "--no-renames",
            "--name-only",
            &baseline,
            &head,
            "--",
        ],
    )?;
    let names = paths
        .lines()
        .filter_map(|path| {
            let (_, name) = path.rsplit_once('/')?;
            (sparse_path(name).ok()?.as_str() == path).then(|| name.to_owned())
        })
        .collect();
    Ok(Some((head, names)))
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
