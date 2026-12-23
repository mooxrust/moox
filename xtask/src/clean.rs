use crate::targets;
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn direct_dirs(path: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(path).with_context(|| format!("Read {}", path.display()))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    Ok(dirs)
}

/// Only remove explicitly known generated paths beneath a canonical root.
/// Refuse symlinks/junctions and paths resolving outside that root.
fn remove(root: &Path, path: &Path) -> Result<()> {
    ensure!(path.starts_with(root) && path != root, "Unsafe clean path");
    let relative = path.strip_prefix(root)?;
    let mut ancestor = root.to_path_buf();
    for component in relative.components() {
        ancestor.push(component);
        match fs::symlink_metadata(&ancestor) {
            Ok(metadata) => {
                ensure!(
                    !metadata.file_type().is_symlink(),
                    "Refusing symlink {}",
                    ancestor.display()
                );
                ensure!(
                    ancestor.canonicalize()? == ancestor,
                    "Refusing redirected path: {}",
                    ancestor.display()
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        }
    }
    ensure!(
        path.is_dir(),
        "Expected generated directory: {}",
        path.display()
    );
    println!("Removing {}", path.display());
    fs::remove_dir_all(path).with_context(|| format!("Remove {}", path.display()))
}

pub fn artifacts() -> Result<()> {
    let root = targets::root()?;
    for app in direct_dirs(&root.join("apps"))? {
        remove(&root, &app.join("build"))?;
    }
    if root.join("packages").is_dir() {
        for package in direct_dirs(&root.join("packages"))? {
            remove(&root, &package.join("dist"))?;
        }
    }
    for module in direct_dirs(&root.join("crates"))? {
        for relative in ["admin/dist", "website/dist", "shell/dist"] {
            remove(&root, &module.join(relative))?;
        }
    }
    // Cargo's own target directory is removed by the just recipe AFTER
    // xtask exits, avoiding deletion of the running executable on Windows.
    Ok(())
}

pub fn cache() -> Result<()> {
    let root = targets::root()?;
    for app in direct_dirs(&root.join("apps"))? {
        remove(&root, &app.join("cache/html"))?;
    }
    Ok(())
}

pub fn all() -> Result<()> {
    artifacts()?;
    cache()?;
    let root = targets::root()?;
    if root.join("packages").is_dir() {
        for package in direct_dirs(&root.join("packages"))? {
            remove(&root, &package.join("node_modules"))?;
        }
    }
    remove(&root, &root.join("node_modules"))
}
