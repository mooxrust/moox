use super::common::{Service, ready_file};
use anyhow::{Context, Result, ensure};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub(super) struct Platform {
    root: PathBuf,
    app_dir: PathBuf,
    app: String,
}

impl Platform {
    pub(super) fn new(root: &Path, app_dir: &Path, app: &str) -> Result<Self> {
        Ok(Self {
            root: root.into(),
            app_dir: app_dir.into(),
            app: app.into(),
        })
    }

    fn unit(&self) -> String {
        format!("moox-app@{}.service", self.app)
    }

    fn job(&self) -> String {
        format!("moox-deploy-{}.service", self.app)
    }

    fn property(&self, property: &str) -> Result<String> {
        let output = Command::new("systemctl")
            .args([
                "--user",
                "show",
                "--all",
                "--value",
                "--property",
                property,
                &self.unit(),
            ])
            .output()
            .context("Query systemd user service")?;
        ensure!(output.status.success(), "Cannot query {}", self.unit());
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    }

    fn action(&self, action: &str) -> Result<()> {
        let status = Command::new("systemctl")
            .args(["--user", action, &self.unit()])
            .status()?;
        ensure!(
            status.success(),
            "systemctl {action} {} failed",
            self.unit()
        );
        Ok(())
    }

    pub(super) fn check(&self) -> Result<()> {
        ensure!(
            self.property("LoadState")? == "loaded",
            "Install {} first",
            self.unit()
        );
        ensure!(
            self.property("Type")? == "exec",
            "{} must use Type=exec (updated template)",
            self.unit()
        );
        let live = self.app_dir.join("live");
        let binary = live.join("bin").join(&self.app);
        let expected = live.to_str().context("Non-UTF-8 live path")?;
        let binary = binary.to_str().context("Non-UTF-8 executable path")?;
        ensure!(
            !binary.chars().any(char::is_whitespace),
            "Use a deployment path without whitespace for the systemd template"
        );
        ensure!(
            self.property("WorkingDirectory")? == expected,
            "{} must run from {expected}",
            self.unit()
        );
        ensure!(
            self.property("ExecStart")?
                .contains(&format!("path={binary} ;")),
            "{} must execute {binary}",
            self.unit()
        );
        ensure!(
            self.property("Environment")?.contains(&format!(
                "MOOX_READY_FILE={}",
                ready_file(&self.app_dir).display()
            )),
            "{} needs the updated portable readiness environment",
            self.unit()
        );
        ensure!(
            self.property("Environment")?.contains(&format!(
                "APP_BASE_PATH={}",
                self.app_dir.join("live").display()
            )),
            "{} needs APP_BASE_PATH for the live release",
            self.unit()
        );
        ensure!(
            self.property("TimeoutStartUSec")? != "infinity"
                && self.property("TimeoutStopUSec")? != "infinity",
            "{} needs bounded start/stop timeouts",
            self.unit()
        );
        ensure!(
            self.property("KillMode")? == "control-group",
            "{} must use KillMode=control-group",
            self.unit()
        );
        Ok(())
    }

    pub(super) fn prepare_job(&self) -> Result<()> {
        // The fixed transient unit name prevents overlapping jobs.
        Ok(())
    }

    pub(super) fn schedule(&self, worker: &Path, fingerprint: &str) -> Result<()> {
        let status = Command::new("systemd-run")
            .current_dir(&self.root)
            .args(["--user", "--collect", "--service-type=exec", "--unit"])
            .arg(self.job())
            .arg("--working-directory")
            .arg(&self.root)
            .arg(worker)
            .args(["promote", &self.app, fingerprint])
            .status()
            .context("Start independent systemd worker")?;
        ensure!(status.success(), "systemd-run failed");
        Ok(())
    }

    pub(super) fn job_hint(&self) -> String {
        format!("journalctl --user -u {}", self.job())
    }
}

impl Service for Platform {
    fn pid(&self) -> Result<Option<u32>> {
        let pid: u32 = self
            .property("MainPID")?
            .parse()
            .context("Invalid systemd MainPID")?;
        Ok(Some(pid).filter(|pid| *pid != 0))
    }

    fn stop(&self) -> Result<()> {
        self.action("stop")?;
        ensure!(
            matches!(
                self.property("ActiveState")?.as_str(),
                "inactive" | "failed"
            ) && self.pid()?.is_none(),
            "{} did not stop",
            self.unit()
        );
        Ok(())
    }

    fn start(&self) -> Result<()> {
        self.action("start")
    }
}
