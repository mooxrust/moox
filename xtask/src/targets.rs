use anyhow::{Context, Result, bail, ensure};
use cargo_metadata::{DependencyKind, Metadata, MetadataCommand, Package, PackageId, TargetKind};
use std::{
    collections::{BTreeSet, HashSet},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontendKind {
    Admin,
    Website,
    Shell,
}

impl FrontendKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Website => "website",
            Self::Shell => "shell",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Frontend {
    pub kind: FrontendKind,
    pub package: String,
    pub source: PathBuf,
    pub dist: PathBuf,
}

#[derive(Debug, Clone)]
pub struct Module {
    pub name: String,
    pub root: PathBuf,
    pub rest: bool,
    pub admin: Option<Frontend>,
    pub website: Option<Frontend>,
    pub shell: Option<Frontend>,
}

impl Module {
    pub fn frontends(&self) -> impl Iterator<Item = &Frontend> {
        self.admin
            .iter()
            .chain(self.website.iter())
            .chain(self.shell.iter())
    }

    pub fn frontend_dirs(&self) -> impl Iterator<Item = PathBuf> + '_ {
        self.frontends().map(|frontend| frontend.source.clone())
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

pub fn valid_package_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|part| part.is_ascii_lowercase() || part.is_ascii_digit() || part == '-')
        && !name.ends_with('-')
}

fn package_ref(config: &serde_json::Value, name: &str, crate_name: &str) -> Result<Option<String>> {
    match config.get(name) {
        None => Ok(None),
        Some(value) => {
            let package = value
                .as_str()
                .with_context(|| format!("{crate_name}: {name} must be a package name"))?;
            ensure!(
                valid_package_name(package),
                "{crate_name}: invalid {name} package name {package}"
            );
            Ok(Some(package.to_owned()))
        }
    }
}

fn frontend(
    workspace: &Path,
    crate_root: &Path,
    crate_name: &str,
    kind: FrontendKind,
    package: String,
) -> Result<Frontend> {
    let source = workspace.join("packages").join(&package);
    let manifest = source.join("package.json");
    ensure!(
        manifest.is_file(),
        "{crate_name}: {} package {package} requires packages/{package}/package.json",
        kind.as_str()
    );
    let contents: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&manifest).with_context(|| format!("Read {}", manifest.display()))?,
    )
    .with_context(|| format!("Parse {}", manifest.display()))?;
    ensure!(
        contents.get("name").and_then(serde_json::Value::as_str) == Some(package.as_str()),
        "{crate_name}: packages/{package}/package.json name must be {package}"
    );
    ensure!(
        contents
            .get("scripts")
            .and_then(|scripts| scripts.get("build"))
            .and_then(serde_json::Value::as_str)
            .is_some(),
        "{crate_name}: packages/{package} requires a build script"
    );
    Ok(Frontend {
        kind,
        package,
        source,
        dist: crate_root.join(kind.as_str()).join("dist"),
    })
}

fn module(package: &Package, crate_root: PathBuf, workspace: &Path) -> Result<Option<Module>> {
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
    let crate_name = package.name.to_string();
    let admin = match package_ref(config, "admin", &crate_name)? {
        Some(name) => Some(frontend(
            workspace,
            &crate_root,
            &crate_name,
            FrontendKind::Admin,
            name,
        )?),
        None => None,
    };
    let website = match package_ref(config, "website", &crate_name)? {
        Some(name) => Some(frontend(
            workspace,
            &crate_root,
            &crate_name,
            FrontendKind::Website,
            name,
        )?),
        None => None,
    };
    let shell = match package_ref(config, "shell", &crate_name)? {
        Some(name) => Some(frontend(
            workspace,
            &crate_root,
            &crate_name,
            FrontendKind::Shell,
            name,
        )?),
        None => None,
    };
    Ok(Some(Module {
        name: crate_name,
        rest: flag("rest")?,
        admin,
        website,
        shell,
        root: crate_root,
    }))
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
                    && let Some(module) = module(dependency, dir, &root)?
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
    use super::{matches_target, valid_package_name};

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

    #[test]
    fn package_names_are_flat() {
        assert!(valid_package_name("moox-core-admin"));
        assert!(valid_package_name("moox-webshell"));
        assert!(!valid_package_name(""));
        assert!(!valid_package_name("Moox"));
        assert!(!valid_package_name("../admin"));
        assert!(!valid_package_name("admin/dist"));
        assert!(!valid_package_name("-admin"));
        assert!(!valid_package_name("admin-"));
    }
}
