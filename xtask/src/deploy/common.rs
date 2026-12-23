use crate::{release, targets};
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

#[cfg(target_os = "linux")]
use super::linux::Platform;
#[cfg(target_os = "macos")]
use super::macos::Platform;

/// The platform adapter controls only the OS-managed application process.
pub(super) trait Service {
    fn pid(&self) -> Result<Option<u32>>;
    fn stop(&self) -> Result<()>;
    fn start(&self) -> Result<()>;
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn app_directory(root: &Path, app: &str) -> Result<PathBuf> {
    ensure!(valid_name(app), "Invalid deployment target");
    let path = root.join("apps").join(app);
    ensure!(
        path.canonicalize()? == path,
        "Deployment app path must not be redirected"
    );
    Ok(path)
}

pub(super) fn ready_file(app_dir: &Path) -> PathBuf {
    app_dir.join(".runtime/ready.pid")
}

pub(super) fn status_file(root: &Path, app: &str) -> PathBuf {
    root.join(".xtask").join(format!("deploy-{app}.json"))
}

fn status(root: &Path, app: &str, fingerprint: &str, state: &str, detail: &str) -> Result<()> {
    let dir = root.join(".xtask");
    let mut temporary = tempfile::NamedTempFile::new_in(&dir)?;
    serde_json::to_writer_pretty(
        temporary.as_file_mut(),
        &json!({
            "app": app, "sha256": fingerprint, "state": state, "detail": detail,
        }),
    )?;
    temporary
        .persist(status_file(root, app))
        .map_err(|error| error.error)?;
    Ok(())
}

#[derive(Clone, Copy)]
struct Readiness {
    timeout: Duration,
    stable: Duration,
    interval: Duration,
}

impl Default for Readiness {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(45),
            stable: Duration::from_secs(2),
            interval: Duration::from_millis(200),
        }
    }
}

fn existing_directory(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(
                meta.is_dir() && !meta.file_type().is_symlink(),
                "Not a regular release directory: {}",
                path.display()
            );
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn prepare_runtime(app_dir: &Path) -> Result<()> {
    // All persistent state, including readiness, is outside the release.
    for name in [".runtime", "data"] {
        let path = app_dir.join(name);
        if !existing_directory(&path)? {
            fs::create_dir(&path)?;
        }
    }
    Ok(())
}

fn clear_readiness(app_dir: &Path) -> Result<()> {
    prepare_runtime(app_dir)?;
    let path = ready_file(app_dir);
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn reported_pid(path: &Path) -> Result<Option<u32>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(
                meta.is_file() && !meta.file_type().is_symlink() && meta.len() <= 32,
                "Invalid readiness file: {}",
                path.display()
            );
            Ok(fs::read_to_string(path)?
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|pid| *pid != 0))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn wait_ready(service: &impl Service, app_dir: &Path, policy: Readiness) -> Result<()> {
    let deadline = Instant::now() + policy.timeout;
    let marker = ready_file(app_dir);
    let mut stable = None::<(u32, Instant)>;
    loop {
        let pid = service.pid()?;
        let reported = reported_pid(&marker)?;
        if let Some(pid) = pid.filter(|pid| Some(*pid) == reported) {
            match stable {
                Some((previous, since)) if previous == pid => {
                    if since.elapsed() >= policy.stable {
                        return Ok(());
                    }
                }
                _ => stable = Some((pid, Instant::now())),
            }
            if policy.stable.is_zero() {
                return Ok(());
            }
        } else {
            stable = None;
        }
        ensure!(
            Instant::now() < deadline,
            "Application did not publish readiness for its managed PID within {:?}",
            policy.timeout
        );
        thread::sleep(policy.interval);
    }
}

fn start_ready(service: &impl Service, app_dir: &Path, policy: Readiness) -> Result<()> {
    clear_readiness(app_dir)?;
    service.start()?;
    wait_ready(service, app_dir, policy)
}

fn restore_old(
    service: &impl Service,
    app_dir: &Path,
    had_live: bool,
    was_running: bool,
    policy: Readiness,
) -> Result<()> {
    if had_live {
        fs::rename(app_dir.join("rollback"), app_dir.join("live"))
            .context("Restore previous live directory")?;
        if was_running {
            start_ready(service, app_dir, policy).context("Restart previous release")?;
        }
    }
    Ok(())
}

/// Promote the already validated directory. Individual directory renames are
/// atomic on the same filesystem; the overall stop/swap/start is not.
/// Keep a temporary previous release only until successful readiness.
fn switch(service: &impl Service, app_dir: &Path, policy: Readiness) -> Result<()> {
    let next = release::candidate(app_dir);
    let live = app_dir.join("live");
    let rollback = app_dir.join("rollback");
    ensure!(existing_directory(&next)?, "Missing candidate");
    ensure!(
        !existing_directory(&rollback)?,
        "An interrupted deployment left rollback/; inspect and recover before retrying"
    );
    let had_live = existing_directory(&live)?;
    let was_running = service.pid()?.is_some();
    ensure!(
        !was_running || had_live,
        "A running service has no live directory; inspect before deployment"
    );
    prepare_runtime(app_dir)?;

    // Even an inactive/restarting registration must be stopped before swapping.
    // Do not move anything unless the service manager confirms it has stopped.
    if let Err(error) = service.stop() {
        // If a stop failed after terminating the old process, attempt to
        // restore it without moving any release directory. Never guess.
        if was_running
            && matches!(service.pid(), Ok(None))
            && let Err(restart) = service
                .stop()
                .and_then(|_| start_ready(service, app_dir, policy))
        {
            bail!("Cannot stop existing release: {error:#}; restart failed: {restart:#}");
        }
        return Err(error.context("Stop existing application registration"));
    }
    ensure!(service.pid()?.is_none(), "Application has not stopped");

    if had_live && let Err(error) = fs::rename(&live, &rollback) {
        if was_running {
            start_ready(service, app_dir, policy).context("Restart unchanged release")?;
        }
        return Err(error).context("Move previous release");
    }

    if let Err(error) = fs::rename(&next, &live) {
        if let Err(restore) = restore_old(service, app_dir, had_live, was_running, policy) {
            bail!("Cannot promote candidate: {error}; recovery failed: {restore:#}");
        }
        return Err(error).context("Promote candidate");
    }

    if let Err(error) = start_ready(service, app_dir, policy) {
        let recovery = (|| -> Result<()> {
            service.stop().context("Stop failed new release")?;
            ensure!(service.pid()?.is_none(), "Failed release did not stop");
            clear_readiness(app_dir)?;
            fs::rename(&live, &next).context("Move failed release out of live")?;
            restore_old(service, app_dir, had_live, was_running, policy)
        })();
        if let Err(recovery) = recovery {
            bail!("New release failed: {error:#}; recovery failed: {recovery:#}");
        }
        bail!("New release failed: {error:#}; previous release restored if present");
    }

    if had_live && let Err(error) = fs::remove_dir_all(&rollback) {
        eprintln!("New release is live; could not remove temporary rollback: {error}");
    }
    Ok(())
}

pub fn execute(target: &str) -> Result<()> {
    let workspace = targets::resolve(target)?;
    let root = workspace.root.canonicalize()?;
    let _lock = release::lock(&root, false)?;
    let mut jobs = Vec::new();

    // Preflight every target before queuing any deployment.
    for app in &workspace.apps {
        let dir = app_directory(&root, &app.name)?;
        ensure!(
            dir.canonicalize()? == app.root.canonicalize()? && app.binary == app.name,
            "Deployment requires matching app folder, package and executable names"
        );
        ensure!(
            !existing_directory(&dir.join("rollback"))?,
            "Interrupted deployment: {}",
            app.name
        );
        let digest = release::verified(&dir, &app.name)?;
        ensure!(
            release::candidate(&dir)
                .join("bin")
                .join(&app.name)
                .is_file(),
            "Candidate executable missing"
        );
        let service = Platform::new(&root, &dir, &app.name)?;
        service.check()?;
        service.prepare_job()?;
        jobs.push((app.name.clone(), digest, service));
    }

    for (app, digest, service) in jobs {
        // An immutable worker, separate from Cargo's target/ and from the
        // application service's process group, survives self-replacement.
        let snapshot = tempfile::Builder::new()
            .prefix("deployer-")
            .tempdir_in(root.join(".xtask"))?;
        let worker = snapshot.path().join("xtask");
        fs::copy(std::env::current_exe()?, &worker)?;
        status(
            &root,
            &app,
            &digest,
            "queued",
            "Awaiting independent service-manager job",
        )?;
        match service.schedule(&worker, &digest) {
            Ok(()) => {
                // promote() owns cleanup. The worker waits for the lock.
                let _ = snapshot.keep();
                println!("Queued {app}; {}", service.job_hint());
            }
            Err(error) => {
                let detail = format!("Could not schedule deployment: {error:#}");
                status(&root, &app, &digest, "failed", &detail)?;
                bail!("{detail}");
            }
        }
    }
    Ok(())
}

pub fn promote(app: &str, expected: &str) -> Result<()> {
    let root = targets::root()?;
    ensure!(valid_name(app), "Invalid deployment target");
    // A worker may have started before its submitting xtask exited.
    let _lock = release::lock(&root, true)?;
    let worker = std::env::current_exe()?;
    let snapshot = worker.parent().context("Missing worker directory")?;
    ensure!(
        snapshot.parent() == Some(root.join(".xtask").as_path())
            && snapshot
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("deployer-")),
        "Internal promotion must run from the detached worker snapshot"
    );

    let attempt = (|| -> Result<()> {
        status(
            &root,
            app,
            expected,
            "running",
            "Checking validated candidate",
        )?;
        let dir = app_directory(&root, app)?;
        ensure!(
            release::verified(&dir, app)? == expected,
            "Candidate changed after deployment was scheduled"
        );
        ensure!(
            release::candidate(&dir).join("bin").join(app).is_file(),
            "Candidate executable missing"
        );
        let service = Platform::new(&root, &dir, app)?;
        service.check()?;
        // A failed deployment must be explicitly revalidated before retrying.
        release::invalidate(&dir)?;
        switch(&service, &dir, Readiness::default())?;
        status(
            &root,
            app,
            expected,
            "succeeded",
            "New application reported readiness",
        )?;
        Ok(())
    })();
    if let Err(error) = &attempt {
        let _ = status(&root, app, expected, "failed", &format!("{error:#}"));
    }
    // Unix allows removing the copied executable while it is running.
    let _ = fs::remove_dir_all(snapshot);
    attempt
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Mock {
        pid: Cell<Option<u32>>,
        fail_next_ready: Cell<bool>,
        marker: PathBuf,
    }
    impl Service for Mock {
        fn pid(&self) -> Result<Option<u32>> {
            Ok(self.pid.get())
        }
        fn stop(&self) -> Result<()> {
            self.pid.set(None);
            Ok(())
        }
        fn start(&self) -> Result<()> {
            self.pid.set(Some(42));
            if !self.fail_next_ready.replace(false) {
                fs::write(&self.marker, "42\n")?;
            }
            Ok(())
        }
    }

    fn policy() -> Readiness {
        Readiness {
            timeout: Duration::from_millis(10),
            stable: Duration::ZERO,
            interval: Duration::from_millis(1),
        }
    }

    fn fixture() -> Result<tempfile::TempDir> {
        let dir = tempfile::tempdir()?;
        fs::create_dir_all(dir.path().join("live"))?;
        fs::create_dir_all(release::candidate(dir.path()))?;
        fs::write(dir.path().join("live/version"), "old")?;
        fs::write(release::candidate(dir.path()).join("version"), "new")?;
        prepare_runtime(dir.path())?;
        Ok(dir)
    }

    #[test]
    fn successful_promotion_removes_temporary_rollback() -> Result<()> {
        let dir = fixture()?;
        let service = Mock {
            pid: Cell::new(Some(1)),
            fail_next_ready: Cell::new(false),
            marker: ready_file(dir.path()),
        };
        switch(&service, dir.path(), policy())?;
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "new");
        assert!(!dir.path().join("rollback").exists());
        assert_eq!(service.pid()?, Some(42));
        Ok(())
    }

    #[test]
    fn failed_readiness_restores_previous_release() -> Result<()> {
        let dir = fixture()?;
        let service = Mock {
            pid: Cell::new(Some(1)),
            fail_next_ready: Cell::new(true),
            marker: ready_file(dir.path()),
        };
        // A stale marker is not allowed to authorize the new process.
        fs::write(&service.marker, "42")?;
        assert!(switch(&service, dir.path(), policy()).is_err());
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "old");
        assert_eq!(
            fs::read_to_string(release::candidate(dir.path()).join("version"))?,
            "new"
        );
        assert_eq!(service.pid()?, Some(42));
        Ok(())
    }

    #[test]
    fn first_deployment_starts_without_rollback() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::create_dir_all(release::candidate(dir.path()))?;
        fs::write(release::candidate(dir.path()).join("version"), "first")?;
        let service = Mock {
            pid: Cell::new(None),
            fail_next_ready: Cell::new(false),
            marker: ready_file(dir.path()),
        };
        switch(&service, dir.path(), policy())?;
        assert_eq!(
            fs::read_to_string(dir.path().join("live/version"))?,
            "first"
        );
        assert!(!dir.path().join("rollback").exists());
        Ok(())
    }

    #[test]
    fn inactive_live_is_preserved_if_candidate_fails() -> Result<()> {
        let dir = fixture()?;
        let service = Mock {
            pid: Cell::new(None),
            fail_next_ready: Cell::new(true),
            marker: ready_file(dir.path()),
        };
        assert!(switch(&service, dir.path(), policy()).is_err());
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "old");
        assert!(service.pid()?.is_none());
        Ok(())
    }

    #[test]
    fn readiness_must_match_managed_pid() -> Result<()> {
        let dir = fixture()?;
        let service = Mock {
            pid: Cell::new(Some(42)),
            fail_next_ready: Cell::new(false),
            marker: ready_file(dir.path()),
        };
        fs::write(&service.marker, "41")?;
        assert!(wait_ready(&service, dir.path(), policy()).is_err());
        fs::write(&service.marker, "42")?;
        wait_ready(&service, dir.path(), policy())?;
        Ok(())
    }
}
