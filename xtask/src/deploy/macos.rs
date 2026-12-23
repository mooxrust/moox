use super::common::{Service, ready_file, status_file};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// A per-user LaunchAgent in the current graphical login domain, plus a
/// distinct one-shot LaunchAgent for each deployment worker.
pub(super) struct Platform {
    root: PathBuf,
    app_dir: PathBuf,
    app: String,
    domain: String,
}

struct JobInfo {
    program: PathBuf,
    pid: Option<u32>,
}

/// launchctl print is a diagnostic interface, not a versioned data API.
/// Match only its top-level fields, and fail closed on unknown output.
fn parse_job_info(text: &str) -> Result<JobInfo> {
    let entries: Vec<_> = text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            let indent = line.len() - trimmed.len();
            let (key, value) = trimmed.split_once(" = ")?;
            if indent == 0 {
                return None;
            }
            Some((indent, key, value.trim()))
        })
        .collect();
    let level = entries
        .iter()
        .map(|(indent, _, _)| *indent)
        .min()
        .context("Unexpected launchctl print output")?;
    let field = |key: &str| {
        entries
            .iter()
            .find(|(indent, name, _)| *indent == level && *name == key)
            .map(|(_, _, value)| *value)
    };
    let program = PathBuf::from(
        field("program")
            .context("launchd did not expose a program path")?
            .trim_matches('"'),
    );
    ensure!(program.is_absolute(), "Unexpected launchd program path");
    let pid = field("pid")
        .map(|pid| pid.parse::<u32>())
        .transpose()
        .context("Unexpected launchd PID")?
        .filter(|pid| *pid != 0);
    // If launchd says the app is running without a recognizable PID, do not
    // proceed as if it were stopped.
    ensure!(
        field("state") != Some("running") || pid.is_some(),
        "launchd reports a running job without a PID"
    );
    Ok(JobInfo { program, pid })
}

fn launchctl() -> Command {
    let mut command = Command::new("/bin/launchctl");
    command.env("LC_ALL", "C");
    command
}

fn launch_info(target: &str) -> Result<Option<JobInfo>> {
    let output = launchctl()
        .args(["print", target])
        .output()
        .with_context(|| format!("Query launchd job {target}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stderr.contains("Could not find service") || stdout.contains("Could not find service") {
            return Ok(None);
        }
        anyhow::bail!("Cannot query launchd job {target}: {stderr}");
    }
    Ok(Some(parse_job_info(std::str::from_utf8(&output.stdout)?)?))
}

fn bootout(target: &str, pid: Option<u32>) -> Result<()> {
    let status = launchctl()
        .args(["bootout", target])
        .status()
        .with_context(|| format!("Unload launchd job {target}"))?;
    ensure!(status.success(), "launchctl bootout {target} failed");
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        // bootout may return before the former process has fully terminated.
        // Signal 0 checks existence; it does not send a terminating signal.
        let alive = if let Some(pid) = pid {
            Command::new("/bin/kill")
                .args(["-0", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .context("Check former launchd process")?
                .success()
        } else {
            false
        };
        if !alive && launch_info(target)?.is_none() {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "launchd job {target} did not stop"
        );
        thread::sleep(Duration::from_millis(200));
    }
}

fn bootstrap(domain: &str, plist: &Path) -> Result<()> {
    let status = launchctl()
        .args(["bootstrap", domain])
        .arg(plist)
        .status()
        .with_context(|| format!("Bootstrap {}", plist.display()))?;
    ensure!(
        status.success(),
        "launchctl bootstrap failed: {}",
        plist.display()
    );
    Ok(())
}

impl Platform {
    pub(super) fn new(root: &Path, app_dir: &Path, app: &str) -> Result<Self> {
        let output = Command::new("/usr/bin/id").arg("-u").output()?;
        ensure!(
            output.status.success(),
            "Cannot determine current macOS user"
        );
        let uid: u32 = std::str::from_utf8(&output.stdout)?.trim().parse()?;
        ensure!(uid != 0, "Use a logged-in macOS user, not sudo/root");
        let domain = format!("gui/{uid}");
        let result = launchctl()
            .args(["print", &domain])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        ensure!(
            result.success(),
            "No accessible launchd GUI domain {domain}; log into macOS first"
        );
        Ok(Self {
            root: root.into(),
            app_dir: app_dir.into(),
            app: app.into(),
            domain,
        })
    }

    fn label(&self) -> String {
        format!("com.moox.app.{}", self.app)
    }

    fn job_label(&self) -> String {
        format!("com.moox.deploy.{}", self.app)
    }

    fn target(&self) -> String {
        format!("{}/{}", self.domain, self.label())
    }

    fn job_target(&self) -> String {
        format!("{}/{}", self.domain, self.job_label())
    }

    fn application_program(&self) -> PathBuf {
        self.app_dir.join("live/bin").join(&self.app)
    }

    fn application_info(&self) -> Result<Option<JobInfo>> {
        let info = launch_info(&self.target())?;
        if let Some(info) = &info {
            ensure!(
                info.program == self.application_program(),
                "The launchd label {} is already used by another installation",
                self.label()
            );
        }
        Ok(info)
    }

    pub(super) fn check(&self) -> Result<()> {
        self.application_info()?;
        // App registration is generated on demand; no root or separate
        // LaunchAgent installation is required for the current login session.
        Ok(())
    }

    pub(super) fn prepare_job(&self) -> Result<()> {
        // A completed one-shot launchd job stays registered but has no PID.
        // Remove ONLY an idle, completed worker belonging to this workspace.
        if let Some(info) = launch_info(&self.job_target())? {
            let folder = info.program.parent().context("Missing worker directory")?;
            ensure!(
                folder.parent() == Some(self.root.join(".xtask").as_path())
                    && folder
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("deployer-")),
                "Deployment label is already used by another workspace"
            );
            ensure!(info.pid.is_none(), "A deployment worker is still running");
            let previous: serde_json::Value = serde_json::from_slice(
                &fs::read(status_file(&self.root, &self.app))
                    .context("Read previous deployment status")?,
            )?;
            ensure!(
                matches!(
                    previous.get("state").and_then(|v| v.as_str()),
                    Some("succeeded" | "failed")
                ),
                "Previous job has no terminal status; inspect it before unloading"
            );
            bootout(&self.job_target(), None)?;
        }
        Ok(())
    }

    pub(super) fn schedule(&self, worker: &Path, fingerprint: &str) -> Result<()> {
        let folder = worker.parent().context("Missing worker directory")?;
        let path = folder.join("deploy.plist");
        let arguments = vec![
            path_string(worker)?,
            "promote".into(),
            self.app.clone(),
            fingerprint.to_owned(),
        ];
        Job {
            label: self.job_label(),
            program: worker.to_path_buf(),
            arguments,
            working_dir: self.root.clone(),
            // launchd workers must retain the developer toolchain PATH.
            environment: BTreeMap::from([(
                "PATH".into(),
                std::env::var("PATH").context("Missing toolchain PATH")?,
            )]),
            keep_alive: false,
            stdout: self
                .root
                .join(".xtask")
                .join(format!("deploy-{}.log", self.app)),
            stderr: self
                .root
                .join(".xtask")
                .join(format!("deploy-{}.err.log", self.app)),
        }
        .write(&path)?;
        bootstrap(&self.domain, &path)
    }

    pub(super) fn job_hint(&self) -> String {
        format!(
            "launchctl print {}; logs: .xtask/deploy-{}.log and .err.log",
            self.job_target(),
            self.app
        )
    }
}

impl Service for Platform {
    fn pid(&self) -> Result<Option<u32>> {
        Ok(self.application_info()?.and_then(|info| info.pid))
    }

    fn stop(&self) -> Result<()> {
        if let Some(info) = self.application_info()? {
            bootout(&self.target(), info.pid)?;
        }
        Ok(())
    }

    fn start(&self) -> Result<()> {
        ensure!(
            self.application_info()?.is_none(),
            "Application service is still registered"
        );
        let config_dir = self.root.join(".xtask/launchd");
        fs::create_dir_all(&config_dir)?;
        let plist = config_dir.join(format!("{}.plist", self.label()));
        let mut environment = BTreeMap::new();
        environment.insert("MOOX_APP".into(), self.app.clone());
        environment.insert("MOOX_MODE".into(), "production".into());
        environment.insert("MOOX_WORKSPACE_DIR".into(), path_string(&self.root)?);
        environment.insert(
            "PATH".into(),
            std::env::var("PATH").context("Missing toolchain PATH")?,
        );
        for (name, path) in [
            ("MOOX_RELEASE_DIR", self.app_dir.join("live")),
            ("MOOX_DATA_DIR", self.app_dir.join("data")),
            ("MOOX_READY_FILE", ready_file(&self.app_dir)),
            ("MOOX_RUNTIME_ENV_FILE", self.app_dir.join("runtime.env")),
            ("APP_BASE_PATH", self.app_dir.join("live")),
        ] {
            environment.insert(name.into(), path_string(&path)?);
        }
        let program = self.application_program();
        Job {
            label: self.label(),
            arguments: vec![path_string(&program)?],
            program,
            working_dir: self.app_dir.join("live"),
            environment,
            keep_alive: true,
            stdout: self.app_dir.join(".runtime/stdout.log"),
            stderr: self.app_dir.join(".runtime/stderr.log"),
        }
        .write(&plist)?;
        bootstrap(&self.domain, &plist)
    }
}

fn path_string(path: &Path) -> Result<String> {
    Ok(path.to_str().context("Non-UTF-8 launchd path")?.to_owned())
}

fn xml(value: &str) -> Result<String> {
    ensure!(
        !value.chars().any(char::is_control),
        "Control character in launchd plist value"
    );
    Ok(value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;"))
}

fn string(value: &str) -> Result<String> {
    Ok(format!("<string>{}</string>\n", xml(value)?))
}

fn pair(key: &str, value: &str) -> Result<String> {
    Ok(format!("<key>{}</key>\n{}", xml(key)?, string(value)?))
}

/// Only simple XML plist types are needed; escape all interpolated values.
/// plutil lints the generated file before launchctl can load it.
struct Job {
    label: String,
    program: PathBuf,
    arguments: Vec<String>,
    working_dir: PathBuf,
    environment: BTreeMap<String, String>,
    keep_alive: bool,
    stdout: PathBuf,
    stderr: PathBuf,
}

impl Job {
    fn render(&self) -> Result<String> {
        let mut plist = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
            <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
            <plist version=\"1.0\">\n<dict>\n",
        );
        plist.push_str(&pair("Label", &self.label)?);
        plist.push_str(&pair("Program", &path_string(&self.program)?)?);
        plist.push_str("<key>ProgramArguments</key>\n<array>\n");
        for argument in &self.arguments {
            plist.push_str(&string(argument)?);
        }
        plist.push_str("</array>\n");
        plist.push_str(&pair("WorkingDirectory", &path_string(&self.working_dir)?)?);
        plist.push_str("<key>EnvironmentVariables</key>\n<dict>\n");
        for (key, value) in &self.environment {
            plist.push_str(&pair(key, value)?);
        }
        plist.push_str("</dict>\n<key>RunAtLoad</key><true/>\n");
        plist.push_str(if self.keep_alive {
            "<key>KeepAlive</key><true/>\n"
        } else {
            "<key>KeepAlive</key><false/>\n"
        });
        plist.push_str("<key>ExitTimeOut</key><integer>30</integer>\n");
        plist.push_str("<key>AbandonProcessGroup</key><false/>\n");
        plist.push_str(&pair("ProcessType", "Background")?);
        plist.push_str(&pair("StandardOutPath", &path_string(&self.stdout)?)?);
        plist.push_str(&pair("StandardErrorPath", &path_string(&self.stderr)?)?);
        plist.push_str("</dict>\n</plist>\n");
        Ok(plist)
    }

    fn write(&self, path: &Path) -> Result<()> {
        fs::write(path, self.render()?)?;
        let status = Command::new("/usr/bin/plutil")
            .arg("-lint")
            .arg(path)
            .status()?;
        ensure!(
            status.success(),
            "Generated launchd plist is invalid: {}",
            path.display()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_top_level_launchd_pid() -> Result<()> {
        let text = "gui/501/com.moox.app.moox = {\n\tstate = running\n\tprogram = /tmp/moox/live/bin/moox\n\tendpoints = {\n\t\tpid = 999\n\t}\n\tpid = 42\n}\n";
        let info = parse_job_info(text)?;
        assert_eq!(info.pid, Some(42));
        assert_eq!(info.program, PathBuf::from("/tmp/moox/live/bin/moox"));
        Ok(())
    }

    #[test]
    fn idle_job_and_unknown_running_pid() -> Result<()> {
        assert!(
            parse_job_info("job = {\n\tstate = not running\n\tprogram = /tmp/xtask\n}")
                .unwrap()
                .pid
                .is_none()
        );
        assert!(parse_job_info("job = {\n\tstate = running\n\tprogram = /tmp/xtask\n}").is_err());
        Ok(())
    }

    #[test]
    fn generated_launchagent_passes_native_plutil() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.plist");
        Job {
            label: "com.moox.test".into(),
            program: PathBuf::from("/bin/echo"),
            arguments: vec!["/bin/echo".into(), "A & B".into()],
            working_dir: dir.path().to_path_buf(),
            environment: BTreeMap::from([("TEST".into(), "<value>".into())]),
            keep_alive: false,
            stdout: dir.path().join("stdout.log"),
            stderr: dir.path().join("stderr.log"),
        }
        .write(&path)?;
        assert!(fs::read_to_string(path)?.contains("A &amp; B"));
        Ok(())
    }

    #[test]
    fn escapes_xml_values() -> Result<()> {
        assert_eq!(
            xml("A & B <x> \"quote\" 'apostrophe'")?,
            "A &amp; B &lt;x&gt; &quot;quote&quot; &apos;apostrophe&apos;"
        );
        assert!(xml("invalid\0").is_err());
        Ok(())
    }
}
