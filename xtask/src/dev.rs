use crate::{
    build::{self, Profile},
    run::{self, Processes},
    targets::{self, Workspace},
};
use anyhow::Result;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    sync::{
        atomic::Ordering,
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    time::{Duration, Instant},
};

type Events = Receiver<notify::Result<Event>>;

fn watch(workspace: &Workspace) -> Result<(RecommendedWatcher, Events)> {
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    // Avoid watching target, node_modules, generated assets or HTML caches.
    for dir in [
        &workspace.root,
        &workspace.root.join("apps"),
        &workspace.root.join("crates"),
        &workspace.root.join("packages"),
    ] {
        if dir.is_dir() {
            watcher.watch(dir, RecursiveMode::NonRecursive)?;
        }
    }

    let mut roots = BTreeSet::new();
    for app in &workspace.apps {
        roots.insert(app.root.clone());
        roots.extend(app.dependency_dirs.iter().cloned());
    }
    for root in roots {
        watcher.watch(&root, RecursiveMode::NonRecursive)?;
        for relative in ["src", "migrations", "templates", "website/templates"] {
            let path = root.join(relative);
            if path.is_dir() {
                watcher.watch(&path, RecursiveMode::Recursive)?;
            }
        }
    }
    for app in &workspace.apps {
        for dir in app.frontend_dirs() {
            watcher.watch(&dir, RecursiveMode::Recursive)?;
        }
    }
    Ok((watcher, rx))
}

fn relevant(event: &Event, root: &Path) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    event.paths.iter().any(|path| {
        let path = path.strip_prefix(root).unwrap_or(path);
        let generated = path.components().any(|part| {
            matches!(
                part.as_os_str().to_str(),
                Some("target" | "node_modules" | "dist" | "build" | "cache" | ".git")
            )
        });
        if generated {
            return false;
        }
        // Crates embed their frontend bundles with `laravel::embed!`, so edits
        // in `packages/` need a frontend rebuild and reinstall before the app
        // binary picks them up.
        let name = path
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or("");
        let extension = path
            .extension()
            .and_then(|part| part.to_str())
            .unwrap_or("");
        matches!(
            name,
            "Cargo.toml"
                | "Cargo.lock"
                | "rust-toolchain.toml"
                | "package.json"
                | "pnpm-lock.yaml"
                | "pnpm-workspace.yaml"
        ) || matches!(
            extension,
            "rs" | "html"
                | "jinja"
                | "jinja2"
                | "j2"
                | "sql"
                | "ts"
                | "tsx"
                | "js"
                | "jsx"
                | "mjs"
                | "cjs"
                | "css"
                | "svg"
        ) || (matches!(event.kind, EventKind::Create(_) | EventKind::Remove(_))
            && extension.is_empty())
    })
}

fn frontend_processes(workspace: &Workspace) -> Result<Processes> {
    let mut processes = Processes::default();
    for app in &workspace.apps {
        let mut dirs = BTreeSet::new();
        for dir in app.frontend_dirs() {
            let package: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("package.json"))?)?;
            if package
                .get("scripts")
                .and_then(|scripts| scripts.get("dev"))
                .is_some()
            {
                dirs.insert(dir);
            }
        }
        if let Some(mut command) = build::frontend_command(&workspace.root, &dirs, "dev", true)? {
            command
                .env("MOOX_APP", &app.name)
                .env("MOOX_MODULES_FILE", build::module_manifest(app)?)
                .env("MOOX_BUILD_DIR", app.root.join("build"));
            processes.spawn(format!("{} frontend", app.name), &mut command, None)?;
        }
    }
    Ok(processes)
}

fn report_exits(processes: &mut Processes) -> Result<()> {
    for (name, status) in processes.poll()? {
        eprintln!("{name} exited with {status}");
    }
    Ok(())
}

pub fn execute(target: &str) -> Result<()> {
    let stop = run::cancellation()?;
    let mut workspace = targets::resolve(target)?;
    let (mut watcher, mut events) = watch(&workspace)?;
    let mut backends = Processes::default();
    let mut frontends = Processes::default();
    let mut rebuild = true;
    let mut initial = true;

    while !stop.load(Ordering::SeqCst) {
        if rebuild {
            rebuild = false;

            // Refresh Cargo metadata after manifest edits.
            let attempt = (|| -> Result<()> {
                let updated = targets::resolve(target)?;
                let (new_watcher, new_events) = watch(&updated)?;
                watcher = new_watcher;
                events = new_events;
                workspace = updated;
                // Build before stopping the previous application.
                let built = build::build_apps(&workspace, Profile::Dev)?;
                if stop.load(Ordering::SeqCst) {
                    return Ok(());
                }
                backends = Processes::default(); // stop old processes
                backends = Processes::apps(built)?;
                // Restart the selected Vite hosts after the rebuild so they
                // keep serving the current sources.
                frontends = Processes::default();
                frontends = frontend_processes(&workspace)?;
                Ok(())
            })();
            if let Err(error) = attempt {
                eprintln!("Development build failed: {error:#}");
                eprintln!(
                    "Waiting for changes; existing processes were kept if compilation failed."
                );
            } else if initial {
                println!(
                    "Watching selected Rust sources, templates and frontend sources. Press Ctrl-C to stop."
                );
                initial = false;
            }
        }

        // Debounce editor save bursts, but cap the wait so a continuous
        // stream of filesystem events cannot postpone compilation forever.
        let mut dirty = false;
        match events.recv_timeout(Duration::from_millis(200)) {
            Ok(Ok(event)) => dirty = relevant(&event, &workspace.root),
            Ok(Err(error)) => eprintln!("Watcher: {error}"),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => anyhow::bail!("File watcher disconnected"),
        }
        if dirty {
            let deadline = Instant::now() + Duration::from_secs(1);
            while Instant::now() < deadline {
                match events.recv_timeout(Duration::from_millis(150)) {
                    Ok(Ok(_)) => {}
                    Ok(Err(error)) => eprintln!("Watcher: {error}"),
                    Err(_) => break,
                }
            }
            rebuild = true;
        }

        report_exits(&mut backends)?;
        report_exits(&mut frontends)?;
        // Keep the watcher alive for the lifetime of the development loop.
        let _ = &watcher;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::ModifyKind;
    use std::path::PathBuf;

    #[test]
    fn ignores_generated_paths() {
        for path in [
            "apps/moox/build/main.rs",
            "packages/datio-webshell/dist/app.js",
            "crates/datio-core/shell/dist/app.js",
            "crates/moox-jobs/admin/dist/style.css",
        ] {
            let event =
                Event::new(EventKind::Modify(ModifyKind::Any)).add_path(PathBuf::from(path));
            assert!(!relevant(&event, Path::new("")));
        }
    }

    #[test]
    fn watches_rust_templates_and_frontend_sources() {
        for path in [
            "crates/test/src/lib.rs",
            "crates/test/website/templates/index.html",
            "packages/datio-webshell/src/routes/__root.tsx",
            "packages/moox-jobs/src/ui.tsx",
            "packages/moox-jobs/src/styles.css",
        ] {
            let event =
                Event::new(EventKind::Modify(ModifyKind::Any)).add_path(PathBuf::from(path));
            assert!(relevant(&event, Path::new("")));
        }
    }
}
