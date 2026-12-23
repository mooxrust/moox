use crate::{
    build::{self, Profile},
    targets::{self, App},
};
use anyhow::{Context, Result, ensure};
use command_group::CommandGroup;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// A workspace-wide advisory lock protects shared frontend outputs and candidates.
/// Rust 1.89+ provides file locks; no external lock daemon is required.
pub fn lock(root: &Path, wait: bool) -> Result<File> {
    let dir = root.join(".xtask");
    fs::create_dir_all(&dir)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("workspace.lock"))?;
    if wait {
        file.lock()?;
    } else {
        file.try_lock()
            .map_err(|error| anyhow::anyhow!("Another xtask operation is active: {error}"))?;
    }
    Ok(file)
}

pub fn candidate(app_dir: &Path) -> PathBuf {
    app_dir.join("build/candidate")
}

fn receipt(app_dir: &Path) -> PathBuf {
    app_dir.join("build/candidate.json")
}

fn proof(app_dir: &Path) -> PathBuf {
    app_dir.join("build/validated.json")
}

fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub fn invalidate(app_dir: &Path) -> Result<()> {
    remove_file(&proof(app_dir))
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    // All receipt readers/writers hold the workspace lock. A partial write
    // after a crash cannot authorize promotion because parsing will fail.
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).with_context(|| format!("Read {}", path.display()))?)
        .with_context(|| format!("Parse {}", path.display()))
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("Missing receipt field {key}"))
}

fn hash_field(hash: &mut Sha256, data: &[u8]) {
    hash.update((data.len() as u64).to_le_bytes());
    hash.update(data);
}

fn hash_file(hash: &mut Sha256, path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    ensure!(
        metadata.is_file() && !metadata.file_type().is_symlink(),
        "Expected a regular file: {}",
        path.display()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        hash.update(metadata.permissions().mode().to_le_bytes());
    }
    hash.update(metadata.len().to_le_bytes());
    let mut file = File::open(path)?;
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(())
}

fn hash_tree(hash: &mut Sha256, root: &Path, dir: &Path) -> Result<()> {
    let entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    let paths: BTreeSet<_> = entries.into_iter().map(|entry| entry.path()).collect();
    for path in paths {
        let relative = path.strip_prefix(root)?;
        hash_field(
            hash,
            relative
                .to_str()
                .context("Non-UTF-8 release path")?
                .as_bytes(),
        );
        let meta = fs::symlink_metadata(&path)?;
        ensure!(
            !meta.file_type().is_symlink(),
            "Symlink in release: {}",
            path.display()
        );
        if meta.is_dir() {
            hash.update(b"D");
            hash_tree(hash, root, &path)?;
        } else {
            hash.update(b"F");
            hash_file(hash, &path)?;
        }
    }
    Ok(())
}

pub fn fingerprint(dir: &Path) -> Result<String> {
    let meta = fs::symlink_metadata(dir)?;
    ensure!(
        meta.is_dir() && !meta.file_type().is_symlink(),
        "Invalid release directory"
    );
    let mut hash = Sha256::new();
    hash_tree(&mut hash, dir, dir)?;
    Ok(format!("{:x}", hash.finalize()))
}

/// Conservative source identity: all tracked and non-ignored untracked files.
/// No tag, commit, checkout or package publication is required.
fn source_fingerprint(root: &Path) -> Result<String> {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .context("Read Git source file list")?;
    ensure!(
        output.status.success(),
        "git ls-files failed; initialize the monorepo first"
    );
    let paths: BTreeSet<_> = output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .collect();
    let mut hash = Sha256::new();
    for raw in paths {
        hash_field(&mut hash, raw);
        let relative = std::str::from_utf8(raw)?;
        let path = root.join(relative);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
                hash.update(b"F");
                hash_file(&mut hash, &path)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => hash.update(b"M"),
            _ => anyhow::bail!("Unsupported source entry: {}", path.display()),
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub fn build(target: &str) -> Result<()> {
    let workspace = targets::resolve(target)?;
    let _lock = lock(&workspace.root, false)?;
    // Invalidate all selected candidates before attempting a new build.
    for app in &workspace.apps {
        invalidate(&app.root)?;
        remove_file(&receipt(&app.root))?;
    }
    let source = source_fingerprint(&workspace.root)?;
    for app in &workspace.apps {
        let build_dir = app.root.join("build");
        fs::create_dir_all(&build_dir)?;
        let stage = tempfile::Builder::new()
            .prefix("candidate-")
            .tempdir_in(&build_dir)?;
        let built = build::build_app(&workspace.root, app, Profile::Release, stage.path())?;
        let binary = built
            .executable
            .file_name()
            .context("Missing executable filename")?;
        let bin_dir = stage.path().join("bin");
        fs::create_dir_all(&bin_dir)?;
        let executable = bin_dir.join(binary);
        ensure!(
            fs::symlink_metadata(&executable)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
            "Frontend build occupied the executable path"
        );
        fs::copy(&built.executable, &executable)?;
        stage_runtime(&app.root, stage.path())?;
        ensure!(
            source_fingerprint(&workspace.root)? == source,
            "Source changed during build; retry"
        );
        let digest = fingerprint(stage.path())?;
        let next = candidate(&app.root);
        if next.exists() {
            ensure!(
                !fs::symlink_metadata(&next)?.file_type().is_symlink(),
                "Redirected candidate"
            );
            fs::remove_dir_all(&next)?;
        }
        // The temporary directory and candidate are on the same filesystem.
        fs::rename(stage.path(), &next)?;
        write_json(
            &receipt(&app.root),
            &json!({
                "app": app.name,
                "binary": binary.to_str().context("Non-UTF-8 executable name")?,
                "source": source,
                "sha256": digest,
            }),
        )?;
        println!("Candidate {}: {digest}", app.name);
    }
    Ok(())
}

fn stage_runtime(app_dir: &Path, stage: &Path) -> Result<()> {
    for name in ["public", "resources", "lang", "database", "storage"] {
        let source = app_dir.join(name);
        if source.is_dir() {
            build::copy_dir(&source, &stage.join(name))?;
        }
    }
    let hot = stage.join("public/hot");
    if hot.is_file() {
        fs::remove_file(hot)?;
    }
    Ok(())
}

fn successful(command: &mut Command, label: &str) -> Result<()> {
    let status = command.status().with_context(|| format!("Start {label}"))?;
    ensure!(status.success(), "{label} failed");
    Ok(())
}

fn quality_gates(root: &Path, app: &App) -> Result<()> {
    let mut names = app.quality_packages.clone();
    names.insert("xtask".to_owned());
    let packages: Vec<_> = names
        .iter()
        .flat_map(|name| ["-p", name.as_str()])
        .collect();
    let release_dir = candidate(&app.root);
    let configure = |command: &mut Command| {
        command
            .env("MOOX_APP", &app.name)
            .env("MOOX_MODULES_FILE", release_dir.join("modules.json"))
            .env("MOOX_BUILD_DIR", &release_dir)
            .env("MOOX_MODE", "validation");
    };
    let mut fmt = Command::new("cargo");
    fmt.current_dir(root)
        .arg("fmt")
        .args(&packages)
        .args(["--", "--check"]);
    successful(&mut fmt, "cargo fmt")?;
    let mut clippy = Command::new("cargo");
    clippy
        .current_dir(root)
        .args(["clippy", "--locked", "--release", "--all-targets"])
        .args(&packages)
        .args(["--", "-D", "warnings"]);
    configure(&mut clippy);
    successful(&mut clippy, "cargo clippy")?;
    let mut test = Command::new("cargo");
    test.current_dir(root)
        .args(["test", "--locked", "--release"])
        .args(&packages);
    configure(&mut test);
    successful(&mut test, "cargo test")?;
    for script in ["typecheck", "lint", "test"] {
        if let Some(mut command) =
            build::frontend_command(root, &app.frontend_dirs(), script, false)?
        {
            configure(&mut command);
            successful(&mut command, script)?;
        }
    }
    Ok(())
}

/// The application must boot in a disposable, non-production environment, run
/// its smoke tests, print MOOX_VALIDATION_OK, then exit 0.
fn smoke_test(app: &App, binary: &str) -> Result<()> {
    let release = candidate(&app.root);
    let scratch = tempfile::tempdir()?;
    let stdout = scratch.path().join("stdout.log");
    let mut command = Command::new(release.join("bin").join(binary));
    command
        .arg("--moox-validate")
        .current_dir(scratch.path())
        .env_clear()
        .env("MOOX_APP", &app.name)
        .env("MOOX_MODE", "validation")
        .env("MOOX_RELEASE_DIR", &release)
        .env("MOOX_DATA_DIR", scratch.path())
        .stdin(Stdio::null())
        .stdout(File::create(&stdout)?)
        .stderr(Stdio::inherit());
    // Windows process initialization may require the OS directory.
    #[cfg(windows)]
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", system_root);
    }
    let mut child = command
        .group_spawn()
        .context("Start candidate smoke test")?;
    let deadline = Instant::now() + Duration::from_secs(60);
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(100)),
            Ok(None) => break Err(anyhow::anyhow!("Candidate smoke test timed out")),
            Err(error) => break Err(error.into()),
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    let status = result?;
    let log = fs::read_to_string(stdout)?;
    ensure!(status.success(), "Candidate smoke test failed: {status}");
    ensure!(
        log.lines().any(|line| line.trim() == "MOOX_VALIDATION_OK"),
        "Candidate did not acknowledge a successful smoke test"
    );
    Ok(())
}

fn read_candidate(app_dir: &Path, app_name: &str) -> Result<Value> {
    let record = read_json(&receipt(app_dir))?;
    ensure!(
        field(&record, "app")? == app_name,
        "Candidate belongs to another app"
    );
    let binary = field(&record, "binary")?;
    ensure!(
        !binary.is_empty()
            && Path::new(binary).file_name().and_then(|n| n.to_str()) == Some(binary),
        "Invalid executable name in candidate receipt"
    );
    ensure!(
        fingerprint(&candidate(app_dir))? == field(&record, "sha256")?,
        "Candidate changed; build and validate again"
    );
    Ok(record)
}

pub fn validate(target: &str) -> Result<()> {
    let workspace = targets::resolve(target)?;
    let _lock = lock(&workspace.root, false)?;
    for app in &workspace.apps {
        invalidate(&app.root)?;
    }
    let source = source_fingerprint(&workspace.root)?;
    for app in &workspace.apps {
        let record = read_candidate(&app.root, &app.name)?;
        ensure!(
            field(&record, "source")? == source,
            "Source changed since build; rebuild {}",
            app.name
        );
        quality_gates(&workspace.root, app)?;
        smoke_test(app, field(&record, "binary")?)?;
        ensure!(
            source_fingerprint(&workspace.root)? == source,
            "Source changed during validation"
        );
        ensure!(
            read_candidate(&app.root, &app.name)? == record,
            "Candidate changed during validation"
        );
        write_json(&proof(&app.root), &record)?;
        println!("Validated {}: {}", app.name, field(&record, "sha256")?);
    }
    Ok(())
}

/// Check candidate bytes and the successful validation receipt. No evaluation
/// of the mutable source tree is required for promotion of this exact release.
pub fn verified(app_dir: &Path, app_name: &str) -> Result<String> {
    let record = read_candidate(app_dir, app_name)?;
    ensure!(
        read_json(&proof(app_dir))? == record,
        "Candidate is not validated; run just validate {app_name}"
    );
    Ok(field(&record, "sha256")?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fingerprint_detects_asset_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("asset.js");
        fs::write(&file, b"one")?;
        let first = fingerprint(dir.path())?;
        fs::write(&file, b"two")?;
        assert_ne!(first, fingerprint(dir.path())?);
        Ok(())
    }

    #[test]
    fn unvalidated_candidate_is_rejected() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let next = candidate(dir.path());
        fs::create_dir_all(next.join("bin"))?;
        fs::write(next.join("bin/moox"), b"binary")?;
        let value = json!({
            "app": "moox", "binary": "moox", "source": "not-used",
            "sha256": fingerprint(&next)?,
        });
        write_json(&receipt(dir.path()), &value)?;
        assert!(verified(dir.path(), "moox").is_err());
        write_json(&proof(dir.path()), &value)?;
        assert!(verified(dir.path(), "moox").is_ok());
        fs::write(next.join("bin/moox"), b"modified")?;
        assert!(verified(dir.path(), "moox").is_err());
        Ok(())
    }
}
