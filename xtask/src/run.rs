use crate::{
    build::{self, BuiltApp, Profile},
    targets,
};
use anyhow::{Context, Result, ensure};
use command_group::{CommandGroup, GroupChild};
use std::{
    fs,
    process::{Command, ExitStatus, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tempfile::TempDir;

pub type StopFlag = Arc<AtomicBool>;

pub fn cancellation() -> Result<StopFlag> {
    let stop = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&stop);
    ctrlc::set_handler(move || signal.store(true, Ordering::SeqCst))?;
    Ok(stop)
}

struct ManagedProcess {
    name: String,
    child: GroupChild,
    _snapshot: Option<TempDir>,
}

impl Drop for ManagedProcess {
    fn drop(&mut self) {
        // Kill the entire group/job, not just pnpm's parent process.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
pub struct Processes {
    children: Vec<ManagedProcess>,
}

impl Processes {
    pub fn spawn(
        &mut self,
        name: String,
        command: &mut Command,
        snapshot: Option<TempDir>,
    ) -> Result<()> {
        println!("Starting {name}");
        let child = command
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .group_spawn()
            .with_context(|| format!("Cannot start {name}"))?;
        self.children.push(ManagedProcess {
            name,
            child,
            _snapshot: snapshot,
        });
        Ok(())
    }

    pub fn apps(built: Vec<BuiltApp>) -> Result<Self> {
        let mut processes = Self::default();
        for build in built {
            // Run a copy, so Cargo can overwrite its own output even on Windows.
            let dir = build.app.root.join("build");
            fs::create_dir_all(&dir)?;
            let snapshot = tempfile::Builder::new().prefix("run-").tempdir_in(&dir)?;
            let executable = snapshot.path().join(
                build
                    .executable
                    .file_name()
                    .context("Missing executable filename")?,
            );
            fs::copy(&build.executable, &executable)?;
            let mut command = Command::new(executable);
            command
                .current_dir(&build.app.root)
                .env("MOOX_APP", &build.app.name)
                .env("MOOX_MODULES_FILE", dir.join("modules.json"))
                .env("MOOX_BUILD_DIR", &dir);
            processes.spawn(build.app.name, &mut command, Some(snapshot))?;
        }
        Ok(processes)
    }

    /// Remove completed processes while leaving successful siblings running.
    pub fn poll(&mut self) -> Result<Vec<(String, ExitStatus)>> {
        let mut exited = Vec::new();
        let mut i = 0;
        while i < self.children.len() {
            if let Some(status) = self.children[i].child.try_wait()? {
                let process = self.children.swap_remove(i);
                exited.push((process.name.clone(), status));
            } else {
                i += 1;
            }
        }
        Ok(exited)
    }

    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }
}

pub fn execute(target: &str) -> Result<()> {
    let stop = cancellation()?;
    let workspace = targets::resolve(target)?;
    let built = build::build_apps(&workspace, Profile::Release)?;
    if stop.load(Ordering::SeqCst) {
        return Ok(());
    }
    let mut processes = Processes::apps(built)?;
    while !stop.load(Ordering::SeqCst) && !processes.is_empty() {
        for (name, status) in processes.poll()? {
            ensure!(status.success(), "{name} exited with {status}");
        }
        thread::sleep(Duration::from_millis(150));
    }
    Ok(())
}
