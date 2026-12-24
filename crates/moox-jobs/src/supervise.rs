use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config;

pub async fn install(load: bool) -> laravel::Result<String> {
    let program = std::env::current_exe()?.canonicalize()?;
    let workdir = std::env::current_dir()?.canonicalize()?;
    let app = app_name(&workdir);
    match std::env::consts::OS {
        "macos" => install_launchd(&program, &workdir, &app, load),
        "linux" => install_systemd(&program, &workdir, &app, load),
        other => Err(laravel::Error::msg(format!(
            "OS-native worker units are not implemented for {other}"
        ))),
    }
}

fn install_launchd(
    program: &Path,
    workdir: &Path,
    app: &str,
    load: bool,
) -> laravel::Result<String> {
    let home = home_dir()?;
    let agents = home.join("Library/LaunchAgents");
    fs::create_dir_all(&agents)?;
    let label = format!("com.moox.jobs.{app}");
    let path = agents.join(format!("{label}.plist"));
    let log_dir = workdir.join("storage/logs");
    fs::create_dir_all(&log_dir)?;
    fs::write(&path, launchd_plist(&label, program, workdir, &log_dir)?)?;
    if load {
        let domain = format!("gui/{}", uid()?);
        let _ = Command::new("launchctl")
            .args(["bootout", &format!("{domain}/{label}")])
            .status();
        let status = Command::new("launchctl")
            .args(["bootstrap", &domain, &path.to_string_lossy()])
            .status()?;
        if !status.success() {
            let loaded = Command::new("launchctl")
                .args(["print", &format!("{domain}/{label}")])
                .status()?;
            if !loaded.success() {
                return Err(laravel::Error::msg("launchctl bootstrap failed"));
            }
        }
    }
    Ok(path.display().to_string())
}

fn install_systemd(
    program: &Path,
    workdir: &Path,
    app: &str,
    load: bool,
) -> laravel::Result<String> {
    let home = home_dir()?;
    let units = home.join(".config/systemd/user");
    fs::create_dir_all(&units)?;
    let path = units.join(format!("moox-jobs-{app}.service"));
    fs::write(&path, systemd_unit(program, workdir)?)?;
    if load {
        let reload = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .status()?;
        if !reload.success() {
            return Err(laravel::Error::msg("systemctl daemon-reload failed"));
        }
        let enable = Command::new("systemctl")
            .args([
                "--user",
                "enable",
                "--now",
                &format!("moox-jobs-{app}.service"),
            ])
            .status()?;
        if !enable.success() {
            return Err(laravel::Error::msg("systemctl enable failed"));
        }
    }
    Ok(path.display().to_string())
}

fn launchd_plist(
    label: &str,
    program: &Path,
    workdir: &Path,
    log_dir: &Path,
) -> laravel::Result<String> {
    let settings = config::settings();
    let queues = settings.queues().join(",");
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>Label</key>
<string>{}</string>
<key>ProgramArguments</key>
<array>
<string>{}</string>
<string>moox-jobs:work</string>
</array>
<key>WorkingDirectory</key>
<string>{}</string>
<key>EnvironmentVariables</key>
<dict>
<key>APP_ENV</key>
<string>production</string>
<key>MOOX_JOBS_QUEUES</key>
<string>{}</string>
<key>MOOX_JOBS_CONCURRENCY</key>
<string>{}</string>
</dict>
<key>RunAtLoad</key>
<true/>
<key>KeepAlive</key>
<true/>
<key>StandardOutPath</key>
<string>{}</string>
<key>StandardErrorPath</key>
<string>{}</string>
</dict>
</plist>
"#,
        xml(label)?,
        xml(&program.display().to_string())?,
        xml(&workdir.display().to_string())?,
        xml(&queues)?,
        settings.concurrency,
        xml(&log_dir.join("moox-jobs.out.log").display().to_string())?,
        xml(&log_dir.join("moox-jobs.err.log").display().to_string())?,
    ))
}

fn systemd_unit(program: &Path, workdir: &Path) -> laravel::Result<String> {
    let settings = config::settings();
    Ok(format!(
        "[Unit]\nDescription=Moox Jobs worker\n\n[Service]\nType=simple\nWorkingDirectory={}\nExecStart={} moox-jobs:work\nEnvironment=APP_ENV=production\nEnvironment=MOOX_JOBS_QUEUES={}\nEnvironment=MOOX_JOBS_CONCURRENCY={}\nRestart=always\nRestartSec=2\nKillSignal=SIGTERM\nTimeoutStopSec=150\n\n[Install]\nWantedBy=default.target\n",
        workdir.display(),
        program.display(),
        settings.queues().join(","),
        settings.concurrency
    ))
}

fn app_name(workdir: &Path) -> String {
    workdir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("app")
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn home_dir() -> laravel::Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| laravel::Error::msg("HOME is not set"))
}

fn uid() -> laravel::Result<u32> {
    let output = Command::new("id").arg("-u").output()?;
    if !output.status.success() {
        return Err(laravel::Error::msg("id -u failed"));
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .map_err(|_| laravel::Error::msg("id -u returned a non-numeric uid"))
}

fn xml(value: &str) -> laravel::Result<String> {
    if value.chars().any(|ch| ch.is_control()) {
        return Err(laravel::Error::msg("control character in unit value"));
    }
    Ok(value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;"))
}
