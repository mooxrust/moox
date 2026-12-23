use anyhow::{Context, Result, bail, ensure};
use cargo_metadata::{DependencyKind, Metadata, MetadataCommand, Package, PackageId, TargetKind};
use std::{
    collections::{BTreeSet, HashSet},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct Module {
    pub name: String,
    pub root: PathBuf,
    pub rest: bool,
    pub admin: bool,
    pub website: bool,
}

impl Module {
    pub fn frontend_dirs(&self) -> impl Iterator<Item = PathBuf> + '_ {
        [("admin", self.admin), ("website", self.website)]
            .into_iter()
            .filter(|(_, enabled)| *enabled)
            .map(|(name, _)| self.root.join(name))
            .filter(|path| path.join("package.json").is_file())
    }
}

#[derive(Debug, Clone)]
pub struct App {
    pub id: PackageId,
    pub name: String,
    pub binary: String,
    pub root: PathBuf,
    pub dependency_dirs: BTreeSet<PathBuf>,
    pub quality_packages: BTreeSet<String>,
    pub modules: Vec<Module>,
}

impl App {
    pub fn frontend_dirs(&self) -> BTreeSet<PathBuf> {
        self.modules
            .iter()
            .flat_map(Module::frontend_dirs)
            .collect()
    }
}

pub struct Workspace {
    pub root: PathBuf,
    pub apps: Vec<App>,
}

pub fn root() -> Result<PathBuf> {
    // xtask is located directly beneath the repository root.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("xtask has no workspace parent")?
        .canonicalize()
        .context("Cannot locate the workspace")
}

fn lock_options(root: &Path) -> Vec<String> {
    if root.join("Cargo.lock").is_file() {
        vec!["--locked".into()]
    } else {
        Vec::new()
    }
}

pub fn metadata() -> Result<Metadata> {
    let root = root()?;
    MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .current_dir(&root)
        .other_options(lock_options(&root))
        .exec()
        .context("cargo metadata failed")
}

fn package_root(package: &Package) -> Result<PathBuf> {
    Ok(package
        .manifest_path
        .as_std_path()
        .parent()
        .context("Package manifest has no parent")?
        .to_path_buf())
}

fn is_direct_child(path: &Path, parent: &Path) -> bool {
    path.parent() == Some(parent)
}

fn binary_name(package: &Package) -> Result<String> {
    let bins: Vec<_> = package
        .targets
        .iter()
        .filter(|target| target.kind.contains(&TargetKind::Bin))
        .collect();
    if let Some(name) = &package.default_run {
        ensure!(
            bins.iter().any(|target| &target.name == name),
            "Invalid default-run for {}",
            package.name
        );
        return Ok(name.clone());
    }
    if bins.len() == 1 {
        return Ok(bins[0].name.clone());
    }
    bail!(
        "{} must have one binary target or declare default-run",
        package.name
    )
}

fn module(package: &Package, root: PathBuf) -> Result<Option<Module>> {
    let Some(config) = package.metadata.get("moox") else {
        return Ok(None);
    };
    ensure!(
        config.is_object(),
        "{}: invalid moox metadata",
        package.name
    );
    let flag = |name: &str| -> Result<bool> {
        match config.get(name) {
            None => Ok(false),
            Some(value) => value
                .as_bool()
                .with_context(|| format!("{}: {name} must be a boolean", package.name)),
        }
    };
    let module = Module {
        name: package.name.to_string(),
        rest: flag("rest")?,
        admin: flag("admin")?,
        website: flag("website")?,
        root,
    };
    if module.admin {
        ensure!(
            module.root.join("admin/package.json").is_file(),
            "{}: admin=true requires admin/package.json",
            module.name
        );
    }
    if module.website {
        ensure!(
            module.root.join("website").is_dir(),
            "{}: website=true requires website/",
            module.name
        );
    }
    Ok(Some(module))
}

fn dependencies(
    metadata: &Metadata,
    id: &PackageId,
    normal_only: bool,
) -> Result<HashSet<PackageId>> {
    let resolve = metadata
        .resolve
        .as_ref()
        .context("Missing dependency graph")?;
    let mut pending = vec![id.clone()];
    let mut visited = HashSet::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id.clone()) {
            continue;
        }
        let node = resolve
            .nodes
            .iter()
            .find(|node| node.id == id)
            .with_context(|| format!("Missing dependency node: {id}"))?;
        for dep in &node.deps {
            // Do not install modules solely used by tests or build scripts.
            if dep.dep_kinds.iter().any(|kind| {
                kind.kind == DependencyKind::Normal
                    || (!normal_only && kind.kind == DependencyKind::Build)
            }) {
                pending.push(dep.pkg.clone());
            }
        }
    }
    Ok(visited)
}

pub fn matches_target(name: &str, target: &str, exact: bool) -> bool {
    target == "all"
        || name == target
        || (!exact
            && name
                .strip_prefix(target)
                .is_some_and(|suffix| suffix.starts_with('-')))
}

pub fn resolve(target: &str) -> Result<Workspace> {
    let metadata = metadata()?;
    let root = metadata.workspace_root.as_std_path().to_path_buf();
    let mut candidates = Vec::new();

    for package in metadata.workspace_packages() {
        let dir = package_root(package)?;
        if is_direct_child(&dir, &root.join("apps")) {
            candidates.push(package);
        }
    }

    let exact = candidates.iter().any(|package| package.name == target);
    let mut apps = Vec::new();
    for package in candidates {
        let name = package.name.to_string();
        if !matches_target(&name, target, exact) {
            continue;
        }
        let ids = dependencies(&metadata, &package.id, true)?;
        let watched_ids = dependencies(&metadata, &package.id, false)?;
        let mut dependency_dirs = BTreeSet::new();
        let mut quality_packages = BTreeSet::from([name.clone()]);
        let mut modules = Vec::new();

        for dependency in &metadata.packages {
            if !watched_ids.contains(&dependency.id) {
                continue;
            }
            let dir = package_root(dependency)?;
            if is_direct_child(&dir, &root.join("crates")) {
                dependency_dirs.insert(dir.clone());
                quality_packages.insert(dependency.name.to_string());
                if ids.contains(&dependency.id)
                    && let Some(module) = module(dependency, dir)?
                {
                    modules.push(module);
                }
            }
        }

        modules.sort_by(|a, b| a.name.cmp(&b.name));
        apps.push(App {
            id: package.id.clone(),
            name,
            binary: binary_name(package)?,
            root: package_root(package)?,
            dependency_dirs,
            quality_packages,
            modules,
        });
    }

    apps.sort_by(|a, b| a.name.cmp(&b.name));
    ensure!(
        !apps.is_empty(),
        "Unknown or empty app/suite target: {target}"
    );
    let mut binaries = HashSet::new();
    for app in &apps {
        ensure!(
            binaries.insert(app.binary.clone()),
            "Selected apps must have distinct binary names: {}",
            app.binary
        );
    }
    Ok(Workspace { root, apps })
}

#[cfg(test)]
mod tests {
    use super::matches_target;

    #[test]
    fn exact_app_precedes_suite() {
        assert!(matches_target("datio", "datio", true));
        assert!(!matches_target("datio-worker", "datio", true));
    }

    #[test]
    fn suite_uses_hyphen_boundary() {
        assert!(matches_target("datio-worker", "datio", false));
        assert!(!matches_target("datio2", "datio", false));
        assert!(matches_target("moox", "all", false));
    }
}
