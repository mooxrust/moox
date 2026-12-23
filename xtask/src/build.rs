use crate::{
    release,
    targets::{App, Workspace},
};
use anyhow::{Context, Result, ensure};
use cargo_metadata::Message;
use serde_json::json;
use std::{
    collections::BTreeSet,
    fs,
    io::BufReader,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Copy)]
pub enum Profile {
    Dev,
    Release,
}

pub struct BuiltApp {
    pub app: App,
    pub executable: PathBuf,
}

/// Use the pnpm launcher supplied by the system toolchain.
pub fn pnpm(root: &Path) -> Command {
    let program = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
    let mut command = Command::new(program);
    command.current_dir(root);
    command
}

pub fn frontend_command(
    root: &Path,
    dirs: &BTreeSet<PathBuf>,
    script: &str,
    parallel: bool,
) -> Result<Option<Command>> {
    if dirs.is_empty() {
        return Ok(None);
    }
    let mut command = pnpm(root);
    command.args(["-r", "--fail-if-no-match"]);
    if parallel {
        command.arg("--parallel");
    }
    for dir in dirs {
        let relative = dir.strip_prefix(root)?;
        let path = relative.to_str().context("Non-UTF-8 frontend path")?;
        let suffix = if parallel { "" } else { "..." };
        let selector = format!("{{./{}}}{suffix}", path.replace('\\', "/"));
        command.args(["--filter", &selector]);
    }
    command.args(["run", "--if-present", script]);
    Ok(Some(command))
}

pub fn execute(target: &str) -> Result<()> {
    release::build(target)
}

pub fn module_manifest(app: &App) -> Result<PathBuf> {
    module_manifest_in(app, &app.root.join("build"))
}

fn module_manifest_in(app: &App, build_dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(build_dir)?;
    let path = build_dir.join("modules.json");
    let modules: Vec<_> = app
        .modules
        .iter()
        .map(|module| {
            json!({
                "name": module.name,
                "root": module.root,
                "rest": module.rest,
                "admin": if module.admin { Some(module.root.join("admin")) } else { None },
                "website": if module.website { Some(module.root.join("website")) } else { None },
            })
        })
        .collect();
    let contents = serde_json::to_vec_pretty(&json!({
        "app": app.name,
        "modules": modules,
    }))?;
    // Avoid unnecessary recompilations triggered by unchanged manifests.
    if fs::read(&path).ok().as_deref() != Some(contents.as_slice()) {
        fs::write(&path, contents)?;
    }
    Ok(path)
}

pub fn build_apps(workspace: &Workspace, profile: Profile) -> Result<Vec<BuiltApp>> {
    let _lock = release::lock(&workspace.root, false)?;
    workspace
        .apps
        .iter()
        .map(|app| build_app(&workspace.root, app, profile, &app.root.join("build")))
        .collect()
}

pub fn build_app(root: &Path, app: &App, profile: Profile, output: &Path) -> Result<BuiltApp> {
    println!("Building {}", app.name);
    let manifest = module_manifest_in(app, output)?;
    if let Some(mut command) = frontend_command(root, &app.frontend_dirs(), "build", false)? {
        command
            .env("MOOX_APP", &app.name)
            .env("MOOX_MODULES_FILE", &manifest)
            .env("MOOX_BUILD_DIR", output);
        let status = command.status().context("Failed to start pnpm")?;
        ensure!(status.success(), "Frontend build failed for {}", app.name);
    }
    let executable = cargo_build(root, app, &manifest, profile, output)?;
    Ok(BuiltApp {
        app: app.clone(),
        executable,
    })
}

fn cargo_build(
    root: &Path,
    app: &App,
    manifest: &Path,
    profile: Profile,
    output: &Path,
) -> Result<PathBuf> {
    let mut command = Command::new("cargo");
    command
        .current_dir(root)
        .args(["build", "--message-format=json-render-diagnostics"])
        .args(["-p", &app.name, "--bin", &app.binary]);
    if root.join("Cargo.lock").is_file() {
        command.arg("--locked");
    }
    command
        .env("MOOX_APP", &app.name)
        .env("MOOX_MODULES_FILE", manifest)
        .env("MOOX_BUILD_DIR", output)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    if matches!(profile, Profile::Release) {
        command.arg("--release");
    }
    let mut child = command.spawn().context("Failed to start cargo build")?;
    let stdout = child.stdout.take().context("Missing cargo stdout")?;
    let mut executable = None;
    for message in Message::parse_stream(BufReader::new(stdout)) {
        match message {
            Ok(Message::CompilerArtifact(artifact))
                if artifact.package_id == app.id && artifact.target.name == app.binary =>
            {
                if let Some(path) = artifact.executable {
                    executable = Some(path.into_std_path_buf());
                }
            }
            Ok(Message::TextLine(line)) => println!("{line}"),
            Ok(_) => {}
            Err(error) => eprintln!("Cargo message: {error}"),
        }
    }
    let status = child.wait()?;
    ensure!(status.success(), "Rust build failed for {}", app.name);
    executable.with_context(|| format!("No executable produced for {}", app.name))
}
