# moox Rust

[moox PHP](https://github.com/mooxphp/moox/) is a framework built with Laravel PHP and Filament PHP. It consists of nearly 100 PHP packages.

moox Rust is a greenfield project using Laravel Rust. It starts as an AI-driven software factory to reimplement moox in Rust.

## Nomenclature

| Term      | Description                                          |
| --------- | ---------------------------------------------------- |
| moox      | Our brand for the ecosystem                          |
| Datio     | Our brand for static data and API services           |
| Laraverse | Our brand for the Laravel package search             |
| moox PHP  | The Laravel PHP based framework                      |
| moox Rust | The newer Laravel Rust based framework               |
| App       | Compiled, executable Rust application                |
| Package   | JavaScript / TypeScript package in the npm ecosystem |
| Crate     | Packages in the Rust ecosystem                       |
| Frontend  | UI for website or admin                              |
| Admin     | NPM package for admin panels                         |
| Website   | NPM package for the website                          |
| Suite     | A set of crates to build a complete solution         |
| Resource  | Migration, Model, Table and Form, Blocks             |
| Block     | Gutenberg editor block with website representation   |
| Theme     | Website templates, styles and assets                 |

## Monorepo

The moox Rust monorepo uses `Self-Evolving Architecture`:

```text
moox Next (Harness) ── compiles ──► moox Build
         ▲                                 │
         └────────── replaces ─────────────┘
```

Generated build, temporary rollback, live, runtime data and HTML cache directories are gitignored. The existing live application is replaced only after the candidate has been built and validated.

The technical Self-Evolving Architecture is implemented by xtask. Both the developer and moox AI use the same commands:

```sh
just build moox
just validate moox
just deploy moox
```

moox AI decides what to change and when to promote. xtask builds, validates and schedules the independent deployment worker. The worker performs the actual replacement and startup verification without depending on the process being replaced. Only one temporary previous release is retained during cutover, not a permanent rollback history. Self-deployment is supported by design on macOS (launchd) and Linux (systemd), with a shared native readiness contract. Windows self-deployment is intentionally not implemented.

The moox Monorepo (moox-rs/moox) structure:

```text
moox/
├── Cargo.toml
├── Cargo.lock
├── pnpm-workspace.yaml
├── pnpm-lock.yaml
├── package.json
├── rust-toolchain.toml
├── justfile
├── .gitignore
├── xtask/
│   ├── Cargo.toml
│   ├── systemd/
│   │   └── moox-app@.service
│   ├── integration/
│   │   ├── readiness.rs
│   │   └── fixture/
│   └── src/
│       ├── main.rs
│       ├── targets.rs
│       ├── build.rs
│       ├── release.rs
│       ├── deploy/
│       │   ├── mod.rs
│       │   ├── common.rs
│       │   ├── macos.rs
│       │   └── linux.rs
│       ├── dev.rs
│       ├── run.rs
│       └── clean.rs
│
├── apps/
│   ├── moox/
│   ├── laraverse/
│   ├── datio-worker/
│   ├── datio-central/
│   ├── datio-api/
│   └── datio-web/
│
└── crates/
    ├── moox-core/
    │   ├── Cargo.toml
    │   ├── src/
    │   ├── admin/
    │   │   ├── package.json
    │   │   └── src/
    │   └── website/
    │       ├── package.json
    │       ├── templates/
    │       └── src/
    │
    ├── moox-ai/
    │   ├── Cargo.toml
    │   ├── src/
    │   ├── admin/
    │   │   ├── package.json
    │   │   └── src/
    │   └── website/
    │       ├── package.json
    │       ├── templates/
    │       └── src/
    │
    └── moox-hub/
        ├── Cargo.toml
        ├── src/
        └── admin/
           ├── package.json
           └── src/
```

moox crates follow the convention:

> API First. Headless by Design. Fullstack by Default.

Public websites follow a complementary convention:

> HTML First. Progressive Enhancement. Islands where needed.

Admin and AI use React, TanStack, Vite, REST and SSE. Websites use MiniJinja, server-rendered HTML, a static file cache, on-demand rendering and automatic prewarming, with optional interactive islands. The progressive-enhancement library and website asset toolchain remain to be decided.

That means for moox-core as an example:

```toml
[package.metadata.moox]
# Provides a REST-API
rest = true
# Registers the Admin
admin = true
# Exposes the Website
website = true
```

## Tooling

The project tooling is provided by the monorepo:

| Tool       | Managed by      | Purpose                             |
| ---------- | --------------- | ----------------------------------- |
| xtask      | Cargo Workspace | Build, development and deployment orchestration |
| Vite       | pnpm            | Frontend bundling and HMR           |
| TypeScript | pnpm            | Type checking                       |
| ESLint     | pnpm            | JavaScript and TypeScript linting   |
| Prettier   | pnpm            | Frontend code formatting            |
| Vitest     | pnpm            | Frontend testing                    |
| MiniJinja  | Cargo           | Website template rendering          |
| notify     | Cargo           | Native file watching in xtask       |

These tools need to be installed globally:

| Tool    | Purpose                                     |
| ------- | ------------------------------------------- |
| Rust    | Systems programming language                |
| Cargo   | Rust package management and compilation     |
| rustup  | Rust toolchain management                   |
| rustfmt | Rust code formatting                        |
| Clippy  | Rust static analysis and linting            |
| Node.js | JavaScript build environment                |
| pnpm    | JavaScript package and workspace management |
| just    | Developer command interface                 |
| Git     | Version control                             |

Laravel Herd is optional on macOS for local domain routing. Linux and the core build/deployment workflow do not depend on Herd.

## Installation

### macOS

Install the Xcode Command Line Tools if needed (`xcode-select --install`).

```bash
# Rust, Cargo and rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Load Rust environment (or restart the shell)
. "$HOME/.cargo/env"

# Rust components
rustup component add rustfmt clippy

# Development tools via Homebrew
brew install node pnpm just git
```

### Linux (Ubuntu / Debian)

```bash
# System dependencies
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev curl git

# Rust, Cargo and rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Load Rust environment
. "$HOME/.cargo/env"

# Rust components
rustup component add rustfmt clippy

# just
cargo install just --locked
```

Follow the [official Node.js-Installation](https://nodejs.org/en/download), then:

```
npm install -g pnpm
```

### Windows

```powershell
# Rust, Cargo and rustup
winget install Rustlang.Rustup

# C/C++ build toolchain
winget install Microsoft.VisualStudio.2022.BuildTools

# Development tools
winget install OpenJS.NodeJS.LTS
winget install Git.Git
winget install Casey.Just
```

Restart PowerShell, then:

```
rustup component add rustfmt clippy
npm install -g pnpm
```

Select the Desktop development with C++ workload and a Windows SDK in Visual Studio Build Tools.

## Project setup

After installation of the system toolchain:

```
git clone https://github.com/moox-rs/moox.git
cd moox

just tools
just setup
just build
just dev
```

For the first greenfield setup, initialize the lockfiles before using frozen or locked recipes:

```bash
cargo generate-lockfile
pnpm install
cargo fmt --all
```

Commit both lockfiles. The planned repository must contain valid workspace members before these commands will succeed. Configure each app’s ports and database before starting all apps.

## Workspaces

**`Cargo.toml`**

```toml
[workspace]
resolver = "3"
members = [
    "apps/*",
    "crates/*",
    "xtask",
]
default-members = ["apps/*"]

[workspace.package]
edition = "2024"

[workspace.dependencies]
```

**`pnpm-workspace.yaml`**

```yaml
packages:
  - "crates/*/admin"
  - "crates/*/website"
```

**`rust-toolchain.toml`**

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

**`package.json`**

```json
{
  "name": "moox",
  "private": true,
  "type": "module",
  "engines": {
    "node": ">=24",
    "pnpm": ">=10"
  },
  "devDependencies": {
    "eslint": "^9.0.0",
    "prettier": "^3.0.0",
    "typescript": "^5.9.0",
    "vite": "^7.0.0",
    "vitest": "^4.0.0"
  }
}
```

**`.gitignore`**

```gitignore
/target/
**/node_modules/
crates/*/admin/dist/
crates/*/website/dist/
apps/*/build/
apps/*/rollback/
apps/*/cache/html/
/.xtask/
apps/*/live/
apps/*/runtime.env
apps/*/data/
apps/*/.runtime/
apps/*/.env
```

**`justfile`**

```makefile
set shell := ["sh", "-eu", "-c"]
set windows-shell := ["cmd.exe", "/c"]

default:
    @just --list

# Display installed tool versions.
tools:
    git --version
    rustup --version
    rustc --version
    cargo --version
    cargo fmt --version
    cargo clippy --version
    node --version
    pnpm --version
    just --version

# Install dependencies from committed lockfiles.
setup: tools
    pnpm install --frozen-lockfile
    cargo fetch --locked

# Build all apps, a suite or an individual app.
build target="all":
    cargo run --locked -p xtask -- build "{{target}}"

# Validate existing release candidates.
validate target="all":
    cargo run --locked -p xtask -- validate "{{target}}"

# Schedule deployment of validated candidates (macOS/launchd or Linux/systemd).
deploy target="all":
    cargo run --locked -p xtask -- deploy "{{target}}"

# Develop all apps, a suite or an individual app.
dev target="all":
    cargo run --locked -p xtask -- dev "{{target}}"

# Build and run all apps, a suite or an individual app.
run target="all":
    cargo run --locked -p xtask -- run "{{target}}"

# Check Rust and TypeScript.
check:
    cargo check --workspace --locked
    pnpm -r --if-present run typecheck

# Run Rust and JavaScript tests.
test:
    cargo test --workspace --locked
    pnpm -r --if-present run test

# Check formatting and linting.
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    pnpm -r --if-present run lint

# Format Rust and frontend source files.
format:
    cargo fmt --all
    pnpm -r --if-present run format

# Run all quality gates.
verify: check test lint

# Apply database migrations for an individual app.
migrate app="moox":
    cd "apps/{{app}}" && cargo run --locked -p "{{app}}" -- migrate

# Update workspace dependencies.
update:
    cargo update
    pnpm update -r

# Remove generated build artifacts. Stop dev/run processes first.
clean:
    cargo run --locked -p xtask -- clean
    cargo clean

# Remove generated website HTML caches.
clean-cache:
    cargo run --locked -p xtask -- clean-cache

# Remove build artifacts, HTML caches and local npm dependencies.
clean-all:
    cargo run --locked -p xtask -- clean-all
    cargo clean

# Display the Rust dependency tree.
tree app="moox":
    cargo tree --locked -p "{{app}}"

# Display Cargo workspace metadata.
metadata:
    cargo metadata --locked --format-version 1

# Configure HTTPS proxies and start the selected apps (macOS).
herd-setup target="all":
    cargo run --locked -p xtask -- herd-setup "{{target}}"

# Register optional aliases against the default moox listener.
herd-aliases:
    just herd-proxy admin.moox 8100
    just herd-proxy api.moox 8100

# Register an additional local HTTPS domain (name without .test).
herd-proxy name port:
    herd proxy "{{name}}" "http://127.0.0.1:{{port}}" --secure

# Secure an existing Herd site.
herd-secure name="moox":
    herd secure "{{name}}"

# Remove HTTPS from an existing Herd site.
herd-unsecure name="moox":
    herd unsecure "{{name}}"

# Show existing reverse proxies, linked sites and certificates.
herd-status:
    herd proxies
    herd links
    herd secured

# Remove one explicitly named reverse proxy (name without .test).
herd-unproxy name:
    herd unproxy "{{name}}"
```

## Available Commands

| Command               | Description                                         |
| --------------------- | --------------------------------------------------- |
| `just`                | List available commands                             |
| `just tools`          | Display installed tool versions                     |
| `just setup`          | Install workspace dependencies                      |
| `just build`          | Build release candidates for all apps |
| `just build <target>` | Build a release candidate for an app or suite |
| `just validate` | Validate all release candidates |
| `just validate <target>` | Validate an app or suite candidate |
| `just deploy` | Schedule validated deployments for all apps (macOS/launchd or Linux/systemd) |
| `just deploy <target>` | Schedule a validated deployment (macOS/launchd or Linux/systemd) |
| `just dev`            | Develop all apps                                    |
| `just dev <target>`   | Develop an app or suite                             |
| `just run`            | Build and run all apps in release mode                        |
| `just run <target>`   | Build and run an app or suite in release mode                 |
| `just check`          | Check Rust and TypeScript                           |
| `just test`           | Run all tests                                       |
| `just lint`           | Check formatting and linting                        |
| `just format`         | Format source files                                 |
| `just verify`         | Run all quality gates                               |
| `just migrate`        | Apply moox database migrations                      |
| `just migrate <app>`  | Apply app-specific database migrations              |
| `just update`         | Update workspace dependencies                       |
| `just clean`          | Remove generated build and Cargo artifacts                    |
| `just clean-cache`    | Remove generated website HTML caches                |
| `just clean-all`      | Remove build artifacts, HTML caches and local npm dependencies |
| `just tree`           | Display the moox dependency tree                    |
| `just tree <app>`     | Display an app-specific dependency tree             |
| `just metadata`       | Display Cargo workspace metadata                    |
| `just herd-setup` | Configure HTTPS routes and start all existing apps (macOS) |
| `just herd-setup <target>` | Configure HTTPS routes and start an app or suite |
| `just herd-aliases` | Register optional moox admin/API HTTPS aliases |
| `just herd-proxy <name> <port>` | Register one local HTTPS reverse proxy |
| `just herd-secure [name]` | Enable HTTPS for an existing Herd site (default moox) |
| `just herd-unsecure [name]` | Disable HTTPS for an existing Herd site (default moox) |
| `just herd-status` | List Herd reverse proxies, linked sites and certificates |
| `just herd-unproxy <name>` | Remove one named reverse proxy |

`build`, `validate`, `deploy`, `dev` and `run` use the same target convention:

| Target          | Applications           |
| --------------- | ---------------------- |
| `all`           | All applications       |
| `moox`          | moox                   |
| `laraverse`     | Laraverse              |
| `datio`         | All Datio applications |
| `datio-worker`  | Datio Worker           |
| `datio-central` | Datio Central          |
| `datio-api`     | Datio API              |
| `datio-web`     | Datio Web              |

## Local Development Routing

On macOS, one command from the repository root configures local HTTPS domains and starts the selected backends and frontend dev hosts, with automatic Rust/template rebuilds:

```sh
just herd-setup
just herd-setup moox
just herd-setup datio
```

No per-app directory changes or separate dev server commands. The invocations are alternatives; Ctrl-C stops the supervised dev session. Herd is the reverse proxy and TLS layer, not a second supervisor. xtask injects application-specific runtime URLs and ports without rewriting the apps' .env files. Linux retains `just dev [target]`. See the implementation notes for the route convention and isolated development domains once a stable release is installed.

## xtask

The repository-local xtask crate orchestrates development, candidate builds, validation and deployment. It replaces cargo-watch with notify and uses supervised processes for local development. Production promotion uses an independent launchd job on macOS or systemd user-service job on Linux, ensuring that stopping moox cannot terminate its own updater. The native adapters share one release switch and readiness protocol. Windows deployment fails explicitly.

**`xtask/Cargo.toml`**

```toml
[package]
name = "xtask"
version = "0.1.0"
edition.workspace = true
publish = false

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
cargo_metadata = "0.23"
notify = "8"
serde_json = "1"
ctrlc = { version = "3", features = ["termination"] }
command-group = "5"
tempfile = "3"
sha2 = "0.10"
```

**`xtask/src/main.rs`**

```rust
#![forbid(unsafe_code)]

mod build;
mod clean;
mod dev;
mod run;
mod release;
mod deploy;
mod targets;
mod herd;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xtask", about = "moox build and development tooling")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build all apps, a suite or an individual app.
    Build {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Run quality gates and validate existing build candidates.
    Validate {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Schedule validated candidates for deployment (macOS/launchd or Linux/systemd).
    Deploy {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Internal detached deployment worker.
    #[command(hide = true)]
    Promote { app: String, fingerprint: String },
    /// Develop selected apps, watching source files.
    Dev {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Configure local HTTPS routing and develop selected apps (macOS).
    HerdSetup {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Build and run selected apps in release mode.
    Run {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Remove generated build artifacts.
    Clean,
    /// Remove generated website HTML caches.
    CleanCache,
    /// Remove generated artifacts, HTML caches and local npm dependencies.
    CleanAll,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Build { target } => build::execute(&target),
        Command::Validate { target } => release::validate(&target),
        Command::Deploy { target } => deploy::execute(&target),
        Command::Promote { app, fingerprint } => deploy::promote(&app, &fingerprint),
        Command::Dev { target } => dev::execute(&target),
        Command::HerdSetup { target } => herd::execute(&target),
        Command::Run { target } => run::execute(&target),
        Command::Clean => {
            let _lock = release::lock(&targets::root()?, false)?;
            clean::artifacts()
        },
        Command::CleanCache => clean::cache(),
        Command::CleanAll => {
            let _lock = release::lock(&targets::root()?, false)?;
            clean::all()
        },
    }
}
```

**`xtask/src/targets.rs`**

```rust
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
    pub herd: Option<serde_json::Value>,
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

pub fn metadata() -> Result<Metadata> {
    let root = root()?;
    MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .current_dir(&root)
        .other_options(vec!["--locked".into()])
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
    ensure!(config.is_object(), "{}: invalid moox metadata", package.name);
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
    let resolve = metadata.resolve.as_ref().context("Missing dependency graph")?;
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

fn matches_target(name: &str, target: &str, exact: bool) -> bool {
    target == "all"
        || name == target
        || (!exact && name.strip_prefix(target).is_some_and(|suffix| suffix.starts_with('-')))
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

    let exact = candidates.iter().any(|package| package.name.to_string() == target);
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
            herd: package.metadata.get("moox").and_then(|value| value.get("herd")).cloned(),
        });
    }

    apps.sort_by(|a, b| a.name.cmp(&b.name));
    ensure!(!apps.is_empty(), "Unknown or empty app/suite target: {target}");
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
```

**`xtask/src/build.rs`**

```rust
use crate::{release, targets::{App, Workspace}};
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
    let modules: Vec<_> = app.modules.iter().map(|module| {
        json!({
            "name": module.name,
            "root": module.root,
            "rest": module.rest,
            "admin": if module.admin { Some(module.root.join("admin")) } else { None },
            "website": if module.website { Some(module.root.join("website")) } else { None },
        })
    }).collect();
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
    workspace.apps.iter().map(|app| {
        build_app(&workspace.root, app, profile, &app.root.join("build"))
    }).collect()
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
    Ok(BuiltApp { app: app.clone(), executable })
}

fn cargo_build(root: &Path, app: &App, manifest: &Path, profile: Profile, output: &Path) -> Result<PathBuf> {
    let mut command = Command::new("cargo");
    command
        .current_dir(root)
        .args(["build", "--locked", "--message-format=json-render-diagnostics"])
        .args(["-p", &app.name, "--bin", &app.binary])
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
```

**`xtask/src/dev.rs`**

```rust
use crate::{build::{self, Profile}, herd::Plan, run::{self, Processes}, targets::{self, Workspace}};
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
    for dir in [&workspace.root, &workspace.root.join("apps"), &workspace.root.join("crates")] {
        watcher.watch(dir, RecursiveMode::NonRecursive)?;
    }

    let mut roots = BTreeSet::new();
    for app in &workspace.apps {
        roots.insert(app.root.clone());
        roots.extend(app.dependency_dirs.iter().cloned());
    }
    for root in roots {
        watcher.watch(&root, RecursiveMode::NonRecursive)?;
        for relative in ["src", "migrations", "templates", "admin/src", "website/src", "website/templates"] {
            let path = root.join(relative);
            if path.is_dir() {
                watcher.watch(&path, RecursiveMode::Recursive)?;
            }
        }
        for relative in ["admin", "website"] {
            let path = root.join(relative);
            if path.is_dir() {
                watcher.watch(&path, RecursiveMode::NonRecursive)?;
            }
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
            matches!(part.as_os_str().to_str(), Some("target" | "node_modules" | "dist" | "build" | "cache" | ".git"))
        });
        if generated {
            return false;
        }
        // Vite handles JS/TS/CSS HMR; Rust and template changes require a rebuild.
        let name = path.file_name().and_then(|part| part.to_str()).unwrap_or("");
        let extension = path.extension().and_then(|part| part.to_str()).unwrap_or("");
        matches!(name, "Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml" | "package.json" | "pnpm-lock.yaml" | "pnpm-workspace.yaml")
            || matches!(extension, "rs" | "html" | "jinja" | "jinja2" | "j2" | "sql")
            || (matches!(event.kind, EventKind::Create(_) | EventKind::Remove(_)) && extension.is_empty())
    })
}

fn frontend_processes(workspace: &Workspace, herd: Option<&Plan>) -> Result<Processes> {
    let mut processes = Processes::default();
    for app in &workspace.apps {
        let mut dirs = BTreeSet::new();
        for dir in app.frontend_dirs() {
            let package: serde_json::Value = serde_json::from_slice(
                &fs::read(dir.join("package.json"))?,
            )?;
            if package.get("scripts").and_then(|scripts| scripts.get("dev")).is_some() {
                dirs.insert(dir);
            }
        }
        if let Some(mut command) = build::frontend_command(&workspace.root, &dirs, "dev", true)? {
            command
                .env("MOOX_APP", &app.name)
                .env("MOOX_MODULES_FILE", build::module_manifest(app)?)
                .env("MOOX_BUILD_DIR", app.root.join("build"));
            if let Some(route) = herd.and_then(|plan| plan.route(&app.name)) {
                route.apply(&mut command);
            }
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
    execute_with_herd(target, None)
}

pub fn execute_with_herd(target: &str, herd: Option<&Plan>) -> Result<()> {
    let stop = run::cancellation()?;
    let mut workspace = targets::resolve(target)?;
    if let Some(plan) = herd {
        plan.check_selection(&workspace)?;
    }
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
                if let Some(plan) = herd {
                    plan.check_selection(&updated)?;
                }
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
                backends = Processes::apps_with_herd(built, herd)?;
                // Restart the selected Vite hosts after dependency/manifest changes.
                // Vite handles ordinary JS/TS/CSS edits without this path.
                frontends = Processes::default();
                frontends = frontend_processes(&workspace, herd)?;
                if let Some(plan) = herd {
                    plan.report_listeners(&stop);
                }
                Ok(())
            })();
            if let Err(error) = attempt {
                eprintln!("Development build failed: {error:#}");
                eprintln!("Waiting for changes; existing processes were kept if compilation failed.");
            } else if initial {
                println!("Watching selected Rust sources and templates. Press Ctrl-C to stop.");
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
    fn ignores_generated_and_hmr_assets() {
        for path in ["crates/test/admin/src/App.tsx", "apps/moox/build/main.rs"] {
            let event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(PathBuf::from(path));
            assert!(!relevant(&event, Path::new("")));
        }
    }

    #[test]
    fn watches_rust_and_templates() {
        for path in ["crates/test/src/lib.rs", "crates/test/website/templates/index.html"] {
            let event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(PathBuf::from(path));
            assert!(relevant(&event, Path::new("")));
        }
    }
}
```

**`xtask/src/herd.rs`**

```rust
use crate::{dev, run::StopFlag, targets::{self, App, Workspace}};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    net::{TcpListener, TcpStream},
    process::Command,
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    domain: String, // Name without the default .test suffix.
    port: u16,
}

impl Route {
    fn new(domain: &str, port: u16) -> Result<Self> {
        ensure!(
            !domain.is_empty() && !domain.ends_with(".test") && domain.len() <= 248
                && domain.split('.').all(|label| {
                    !label.is_empty() && label.len() <= 63
                        && !label.starts_with('-') && !label.ends_with('-')
                        && label.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                }),
            "Invalid Herd domain name (omit .test): {domain}"
        );
        ensure!(port >= 1024, "Herd upstream port must be at least 1024");
        Ok(Self { domain: domain.into(), port })
    }

    fn from_config(name: &str, config: Option<&Value>, live: bool) -> Result<Option<Self>> {
        let default = match name {
            "moox" => Some(("moox", 8100)),
            "laraverse" => Some(("laraverse", 8101)),
            "datio-central" => Some(("central.datio", 8102)),
            "datio-api" => Some(("api.datio", 8103)),
            "datio-web" => Some(("datio", 8104)),
            _ => None,
        };
        let route = match config {
            Some(Value::Bool(false)) => return Ok(None),
            Some(value) => {
                let domain = value.get("domain").and_then(Value::as_str)
                    .with_context(|| format!("{name}: moox.herd.domain must be a string"))?;
                let port = value.get("port").and_then(Value::as_u64)
                    .and_then(|port| u16::try_from(port).ok())
                    .with_context(|| format!("{name}: moox.herd.port must be a valid port"))?;
                Self::new(domain, port)?
            }
            None => match default {
                Some((domain, port)) => Self::new(domain, port)?,
                None => return Ok(None),
            },
        };
        if live {
            // Do not repoint the stable harness once a release exists.
            let port = route.port.checked_add(10).context("Herd development port overflow")?;
            Ok(Some(Self::new(&format!("{}-dev", route.domain), port)?))
        } else {
            Ok(Some(route))
        }
    }

    fn for_app(app: &App) -> Result<Option<Self>> {
        Self::from_config(
            &app.name,
            app.herd.as_ref(),
            app.root.join("live").exists() || app.root.join("rollback").exists(),
        )
    }

    fn upstream(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn url(&self) -> String {
        format!("https://{}.test", self.domain)
    }

    pub fn apply(&self, command: &mut Command) {
        command
            .env("SERVER_HOST", "127.0.0.1")
            .env("SERVER_PORT", self.port.to_string())
            .env("APP_URL", self.url());
    }

    fn report_https(&self) {
        let url = self.url();
        // Do not disable certificate validation or follow redirects. An HTTP
        // response proves that the external route can be reached, not app health.
        match Command::new("curl")
            .args(["--noproxy", "*", "--silent", "--show-error", "--output", "/dev/null",
                "--write-out", "%{http_code}", "--max-time", "5", &url])
            .output()
        {
            Ok(output) if output.status.success() => {
                let code = String::from_utf8_lossy(&output.stdout);
                if code == "502" || code == "503" || code == "504" {
                    eprintln!("Herd route {url} returned HTTP {code}; inspect proxy and backend logs");
                } else if code.starts_with('5') {
                    eprintln!("Herd route {url} returned HTTP {code}; inspect application logs (e.g. database connection)");
                } else {
                    println!("HTTPS: {url} (HTTP {code})");
                }
            }
            Ok(output) => eprintln!("HTTPS probe failed for {url}: {}", String::from_utf8_lossy(&output.stderr).trim()),
            Err(error) => eprintln!("Cannot probe HTTPS at {url}: {error}"),
        }
    }

    fn matches_site(&self, cell: &str) -> bool {
        let cell = cell.trim().trim_end_matches('/');
        cell == self.domain.as_str()
            || cell == format!("{}.test", self.domain)
            || cell == self.url()
            || cell == format!("http://{}.test", self.domain)
    }

    fn row_mentions(&self, row: &str) -> bool {
        row.split('|').any(|cell| self.matches_site(cell))
    }
}

pub struct Plan {
    apps: BTreeMap<String, Option<Route>>,
}

impl Plan {
    fn new(workspace: &Workspace) -> Result<Self> {
        let mut apps = BTreeMap::new();
        let mut domains = BTreeSet::new();
        let mut ports = BTreeSet::new();
        for app in &workspace.apps {
            let route = Route::for_app(app)?;
            if let Some(route) = &route {
                ensure!(domains.insert(route.domain.clone()), "Duplicate Herd domain: {}", route.domain);
                ensure!(ports.insert(route.port), "Duplicate Herd upstream port: {}", route.port);
            }
            apps.insert(app.name.clone(), route);
        }
        Ok(Self { apps })
    }

    pub fn route(&self, app: &str) -> Option<&Route> {
        self.apps.get(app).and_then(Option::as_ref)
    }

    pub fn check_selection(&self, workspace: &Workspace) -> Result<()> {
        // A newly added app or changed route needs a new Herd setup, not an
        // unconfigured process started by the source watcher.
        let current = Self::new(workspace)?;
        ensure!(self.apps == current.apps, "Herd targets or routes changed; stop this session and run just herd-setup again");
        Ok(())
    }

    fn register(&self) -> Result<()> {
        let routes: Vec<_> = self.apps.values().filter_map(Option::as_ref).collect();
        if routes.is_empty() {
            return Ok(());
        }
        // Check all ports before changing any Herd configuration. Do not stop or
        // replace an arbitrary listener; the OS can still race after this check.
        for route in &routes {
            drop(TcpListener::bind(("127.0.0.1", route.port))
                .with_context(|| format!("Port {} is occupied or unavailable; stop the old dev/run session or choose another Herd port", route.port))?);
        }

        // Check the documented site tables for existing explicit links/proxies.
        // Never unlink sites or remove existing proxy configurations automatically.
        let links = herd_output(&["links"])?;
        let proxies = herd_output(&["proxies"])?;
        for route in &routes {
            ensure!(
                !links.lines().any(|line| route.row_mentions(line)),
                "{} is already linked in Herd; choose another domain or resolve the old link first",
                route.url()
            );
            for row in proxies.lines().filter(|row| route.row_mentions(row)) {
                let upstream = route.upstream();
                ensure!(
                    row.split('|').any(|cell| cell.trim().trim_end_matches('/') == upstream.as_str()),
                    "{} already has a different or unrecognized proxy target; inspect just herd-status",
                    route.url()
                );
            }
        }

        let help = Command::new("herd").args(["proxy", "--help"]).output()
            .context("Cannot execute Herd CLI")?;
        let secure_flag = help.status.success()
            && String::from_utf8_lossy(&help.stdout).contains("--secure");
        let secured = herd_output(&["secured"])?;
        for route in routes {
            let exists = proxies.lines().any(|row| route.row_mentions(row));
            let has_tls = secured.lines().any(|row| route.row_mentions(row));
            let upstream = route.upstream();
            if !(exists && has_tls) {
                if secure_flag {
                    // Create (or upgrade) a secure proxy as one operation.
                    herd(&["proxy", &route.domain, &upstream, "--secure"])?;
                } else {
                    if !exists {
                        herd(&["proxy", &route.domain, &upstream])?;
                    }
                    herd(&["secure", &route.domain])?;
                }
            }
            println!("Herd: {} -> {upstream}", route.url());
        }
        // Confirm that both the proxy and its certificate were retained; a
        // standalone secure command must not turn a proxy into a regular site.
        let proxies = herd_output(&["proxies"])?;
        let secured = herd_output(&["secured"])?;
        for route in self.apps.values().filter_map(Option::as_ref) {
            let upstream = route.upstream();
            ensure!(
                proxies.lines().any(|row| route.row_mentions(row)
                    && row.split('|').any(|cell| cell.trim().trim_end_matches('/') == upstream.as_str())),
                "Herd proxy not confirmed for {}; inspect just herd-status",
                route.url()
            );
            ensure!(
                secured.lines().any(|row| route.row_mentions(row)),
                "Herd certificate not confirmed for {}; inspect just herd-status",
                route.url()
            );
        }
        Ok(())
    }

    pub fn report_listeners(&self, stop: &StopFlag) {
        let mut pending: Vec<_> = self.apps.values().filter_map(Option::as_ref).collect();
        let deadline = Instant::now() + Duration::from_secs(30);
        while !pending.is_empty() && !stop.load(Ordering::SeqCst) && Instant::now() < deadline {
            pending.retain(|route| {
                if TcpStream::connect_timeout(&([127, 0, 0, 1], route.port).into(), Duration::from_millis(250)).is_ok() {
                    println!("HTTP listener reachable: {}", route.upstream());
                    route.report_https();
                    false
                } else {
                    true
                }
            });
            if !pending.is_empty() {
                thread::sleep(Duration::from_millis(200));
            }
        }
        if !stop.load(Ordering::SeqCst) {
            for route in pending {
                eprintln!("{}: no HTTP listener at {} after 30s; inspect application startup logs", route.url(), route.upstream());
            }
        }
    }
}

fn herd(args: &[&str]) -> Result<()> {
    let status = Command::new("herd").args(args).status()
        .context("Cannot execute Herd CLI; install/start Laravel Herd for macOS")?;
    ensure!(status.success(), "herd {} failed: {status}", args.join(" "));
    Ok(())
}

fn herd_output(args: &[&str]) -> Result<String> {
    let output = Command::new("herd").args(args).output()
        .context("Cannot execute Herd CLI; install/start Laravel Herd for macOS")?;
    ensure!(output.status.success(), "herd {} failed: {}", args.join(" "), String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn execute(target: &str) -> Result<()> {
    ensure!(cfg!(target_os = "macos"), "Herd setup is supported on macOS only; use just dev on Linux");
    let workspace = targets::resolve(target)?;
    let plan = Plan::new(&workspace)?;
    plan.register()?;
    println!("Starting development processes; first compilation may take a moment. Ctrl-C stops this session.");
    dev::execute_with_herd(target, Some(&plan))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn conventional_routes_and_worker() {
        let moox = Route::from_config("moox", None, false).unwrap().unwrap();
        assert_eq!(moox.url(), "https://moox.test");
        assert_eq!(moox.upstream(), "http://127.0.0.1:8100");
        assert!(Route::from_config("datio-worker", None, false).unwrap().is_none());
    }

    #[test]
    fn stable_release_keeps_its_address() {
        let dev = Route::from_config("moox", None, true).unwrap().unwrap();
        assert_eq!(dev.url(), "https://moox-dev.test");
        assert_eq!(dev.port, 8110);
    }

    #[test]
    fn custom_routes_and_validation() {
        let custom = json!({"domain": "alf-mx", "port": 8120});
        let route = Route::from_config("alf-mx", Some(&custom), false).unwrap().unwrap();
        assert_eq!(route.url(), "https://alf-mx.test");
        assert!(Route::from_config("moox", Some(&json!(false)), false).unwrap().is_none());
        assert!(Route::from_config("moox", Some(&json!({"domain": "bad.test", "port": 8100})), false).is_err());
    }

    #[test]
    fn exact_site_match_avoids_substring_collision() {
        let route = Route::new("moox", 8100).unwrap();
        assert!(route.row_mentions("| moox | X | https://moox.test | http://127.0.0.1:8100 |"));
        assert!(!route.row_mentions("| admin.moox | X | https://admin.moox.test |"));
    }

    #[test]
    fn launch_env_uses_external_url_and_loopback() {
        let route = Route::new("moox", 8100).unwrap();
        let mut cmd = Command::new("example");
        route.apply(&mut cmd);
        let env: BTreeMap<_, _> = cmd.get_envs().map(|(key, value)| (
            key.to_string_lossy().to_string(),
            value.unwrap().to_string_lossy().to_string(),
        )).collect();
        assert_eq!(env["SERVER_HOST"], "127.0.0.1");
        assert_eq!(env["SERVER_PORT"], "8100");
        assert_eq!(env["APP_URL"], "https://moox.test");
    }
}
```

**`xtask/src/run.rs`**

```rust
use crate::{build::{self, BuiltApp, Profile}, herd::Plan, targets};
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
        self.children.push(ManagedProcess { name, child, _snapshot: snapshot });
        Ok(())
    }

    pub fn apps(built: Vec<BuiltApp>) -> Result<Self> {
        Self::apps_with_herd(built, None)
    }

    pub fn apps_with_herd(built: Vec<BuiltApp>, herd: Option<&Plan>) -> Result<Self> {
        let mut processes = Self::default();
        for build in built {
            // Run a copy, so Cargo can overwrite its own output even on Windows.
            let dir = build.app.root.join("build");
            fs::create_dir_all(&dir)?;
            let snapshot = tempfile::Builder::new().prefix("run-").tempdir_in(&dir)?;
            let executable = snapshot.path().join(
                build.executable.file_name().context("Missing executable filename")?,
            );
            fs::copy(&build.executable, &executable)?;
            let mut command = Command::new(executable);
            command
                .current_dir(&build.app.root)
                .env("MOOX_APP", &build.app.name)
                .env("MOOX_MODULES_FILE", dir.join("modules.json"))
                .env("MOOX_BUILD_DIR", &dir);
            if let Some(route) = herd.and_then(|plan| plan.route(&build.app.name)) {
                route.apply(&mut command);
            }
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
```

**`xtask/src/clean.rs`**

```rust
use crate::targets;
use anyhow::{Context, Result, ensure};
use std::{fs, path::{Path, PathBuf}};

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
                ensure!(!metadata.file_type().is_symlink(), "Refusing symlink {}", ancestor.display());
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
    ensure!(path.is_dir(), "Expected generated directory: {}", path.display());
    println!("Removing {}", path.display());
    fs::remove_dir_all(path).with_context(|| format!("Remove {}", path.display()))
}

pub fn artifacts() -> Result<()> {
    let root = targets::root()?;
    for app in direct_dirs(&root.join("apps"))? {
        remove(&root, &app.join("build"))?;
    }
    for module in direct_dirs(&root.join("crates"))? {
        for relative in ["admin/dist", "website/dist"] {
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
    for module in direct_dirs(&root.join("crates"))? {
        for relative in ["admin/node_modules", "website/node_modules"] {
            remove(&root, &module.join(relative))?;
        }
    }
    remove(&root, &root.join("node_modules"))
}
```

**`xtask/src/release.rs`**

```rust
use crate::{
    build::{self, Profile},
    targets::{self, App},
};
use anyhow::{Context, Result, ensure};
use command_group::CommandGroup;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// A workspace-wide advisory lock protects shared frontend outputs and candidates.
/// Rust 1.89+ provides file locks; no external lock daemon is required.
pub fn lock(root: &Path, wait: bool) -> Result<File> {
    let dir = root.join(".xtask");
    fs::create_dir_all(&dir)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("workspace.lock"))?;
    if wait {
        file.lock()?;
    } else {
        file.try_lock().map_err(|error| {
            anyhow::anyhow!("Another xtask operation is active: {error}")
        })?;
    }
    Ok(file)
}

pub fn candidate(app_dir: &Path) -> PathBuf {
    app_dir.join("build/candidate")
}

fn receipt(app_dir: &Path) -> PathBuf {
    app_dir.join("build/candidate.json")
}

fn proof(app_dir: &Path) -> PathBuf {
    app_dir.join("build/validated.json")
}

fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub fn invalidate(app_dir: &Path) -> Result<()> {
    remove_file(&proof(app_dir))
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    // All receipt readers/writers hold the workspace lock. A partial write
    // after a crash cannot authorize promotion because parsing will fail.
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).with_context(|| format!("Read {}", path.display()))?)
        .with_context(|| format!("Parse {}", path.display()))
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value.get(key).and_then(Value::as_str)
        .with_context(|| format!("Missing receipt field {key}"))
}

fn hash_field(hash: &mut Sha256, data: &[u8]) {
    hash.update((data.len() as u64).to_le_bytes());
    hash.update(data);
}

fn hash_file(hash: &mut Sha256, path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    ensure!(metadata.is_file() && !metadata.file_type().is_symlink(),
        "Expected a regular file: {}", path.display());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        hash.update(metadata.permissions().mode().to_le_bytes());
    }
    hash.update(metadata.len().to_le_bytes());
    let mut file = File::open(path)?;
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
    }
    Ok(())
}

fn hash_tree(hash: &mut Sha256, root: &Path, dir: &Path) -> Result<()> {
    let entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    let paths: BTreeSet<_> = entries.into_iter().map(|entry| entry.path()).collect();
    for path in paths {
        let relative = path.strip_prefix(root)?;
        hash_field(hash, relative.to_str().context("Non-UTF-8 release path")?.as_bytes());
        let meta = fs::symlink_metadata(&path)?;
        ensure!(!meta.file_type().is_symlink(), "Symlink in release: {}", path.display());
        if meta.is_dir() {
            hash.update(b"D");
            hash_tree(hash, root, &path)?;
        } else {
            hash.update(b"F");
            hash_file(hash, &path)?;
        }
    }
    Ok(())
}

pub fn fingerprint(dir: &Path) -> Result<String> {
    let meta = fs::symlink_metadata(dir)?;
    ensure!(meta.is_dir() && !meta.file_type().is_symlink(), "Invalid release directory");
    let mut hash = Sha256::new();
    hash_tree(&mut hash, dir, dir)?;
    Ok(format!("{:x}", hash.finalize()))
}

/// Conservative source identity: all tracked and non-ignored untracked files.
/// No tag, commit, checkout or package publication is required.
fn source_fingerprint(root: &Path) -> Result<String> {
    let output = Command::new("git").current_dir(root)
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .output().context("Read Git source file list")?;
    ensure!(output.status.success(), "git ls-files failed; initialize the monorepo first");
    let paths: BTreeSet<_> = output.stdout.split(|byte| *byte == 0)
        .filter(|path| !path.is_empty()).collect();
    let mut hash = Sha256::new();
    for raw in paths {
        hash_field(&mut hash, raw);
        let relative = std::str::from_utf8(raw)?;
        let path = root.join(relative);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
                hash.update(b"F");
                hash_file(&mut hash, &path)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => hash.update(b"M"),
            _ => anyhow::bail!("Unsupported source entry: {}", path.display()),
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub fn build(target: &str) -> Result<()> {
    let workspace = targets::resolve(target)?;
    let _lock = lock(&workspace.root, false)?;
    // Invalidate all selected candidates before attempting a new build.
    for app in &workspace.apps {
        invalidate(&app.root)?;
        remove_file(&receipt(&app.root))?;
    }
    let source = source_fingerprint(&workspace.root)?;
    for app in &workspace.apps {
        let build_dir = app.root.join("build");
        fs::create_dir_all(&build_dir)?;
        let stage = tempfile::Builder::new().prefix("candidate-").tempdir_in(&build_dir)?;
        let built = build::build_app(&workspace.root, app, Profile::Release, stage.path())?;
        let binary = built.executable.file_name().context("Missing executable filename")?;
        let bin_dir = stage.path().join("bin");
        fs::create_dir_all(&bin_dir)?;
        let executable = bin_dir.join(binary);
        ensure!(fs::symlink_metadata(&executable).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
            "Frontend build occupied the executable path");
        fs::copy(&built.executable, &executable)?;
        ensure!(source_fingerprint(&workspace.root)? == source, "Source changed during build; retry");
        let digest = fingerprint(stage.path())?;
        let next = candidate(&app.root);
        if next.exists() {
            ensure!(!fs::symlink_metadata(&next)?.file_type().is_symlink(), "Redirected candidate");
            fs::remove_dir_all(&next)?;
        }
        // The temporary directory and candidate are on the same filesystem.
        fs::rename(stage.path(), &next)?;
        write_json(&receipt(&app.root), &json!({
            "app": app.name,
            "binary": binary.to_str().context("Non-UTF-8 executable name")?,
            "source": source,
            "sha256": digest,
        }))?;
        println!("Candidate {}: {digest}", app.name);
    }
    Ok(())
}

fn successful(command: &mut Command, label: &str) -> Result<()> {
    let status = command.status().with_context(|| format!("Start {label}"))?;
    ensure!(status.success(), "{label} failed");
    Ok(())
}

fn quality_gates(root: &Path, app: &App) -> Result<()> {
    let mut names = app.quality_packages.clone();
    names.insert("xtask".to_owned());
    let packages: Vec<_> = names.iter().flat_map(|name| ["-p", name.as_str()]).collect();
    let release_dir = candidate(&app.root);
    let configure = |command: &mut Command| {
        command.env("MOOX_APP", &app.name)
            .env("MOOX_MODULES_FILE", release_dir.join("modules.json"))
            .env("MOOX_BUILD_DIR", &release_dir)
            .env("MOOX_MODE", "validation");
    };
    let mut fmt = Command::new("cargo");
    fmt.current_dir(root).arg("fmt").args(&packages).args(["--", "--check"]);
    successful(&mut fmt, "cargo fmt")?;
    let mut clippy = Command::new("cargo");
    clippy.current_dir(root).args(["clippy", "--locked", "--release", "--all-targets"])
        .args(&packages).args(["--", "-D", "warnings"]);
    configure(&mut clippy);
    successful(&mut clippy, "cargo clippy")?;
    let mut test = Command::new("cargo");
    test.current_dir(root).args(["test", "--locked", "--release"]).args(&packages);
    configure(&mut test);
    successful(&mut test, "cargo test")?;
    for script in ["typecheck", "lint", "test"] {
        if let Some(mut command) = build::frontend_command(root, &app.frontend_dirs(), script, false)? {
            configure(&mut command);
            successful(&mut command, script)?;
        }
    }
    Ok(())
}

/// The application must boot in a disposable, non-production environment, run
/// its smoke tests, print MOOX_VALIDATION_OK, then exit 0.
fn smoke_test(app: &App, binary: &str) -> Result<()> {
    let release = candidate(&app.root);
    let scratch = tempfile::tempdir()?;
    let stdout = scratch.path().join("stdout.log");
    let mut command = Command::new(release.join("bin").join(binary));
    command
        .arg("--moox-validate")
        .current_dir(scratch.path())
        .env_clear()
        .env("MOOX_APP", &app.name)
        .env("MOOX_MODE", "validation")
        .env("MOOX_RELEASE_DIR", &release)
        .env("MOOX_DATA_DIR", scratch.path())
        .stdin(Stdio::null())
        .stdout(File::create(&stdout)?)
        .stderr(Stdio::inherit());
    // Windows process initialization may require the OS directory.
    #[cfg(windows)]
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", system_root);
    }
    let mut child = command.group_spawn().context("Start candidate smoke test")?;
    let deadline = Instant::now() + Duration::from_secs(60);
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(100)),
            Ok(None) => break Err(anyhow::anyhow!("Candidate smoke test timed out")),
            Err(error) => break Err(error.into()),
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    let status = result?;
    let log = fs::read_to_string(stdout)?;
    ensure!(status.success(), "Candidate smoke test failed: {status}");
    ensure!(log.lines().any(|line| line.trim() == "MOOX_VALIDATION_OK"),
        "Candidate did not acknowledge a successful smoke test");
    Ok(())
}

fn read_candidate(app_dir: &Path, app_name: &str) -> Result<Value> {
    let record = read_json(&receipt(app_dir))?;
    ensure!(field(&record, "app")? == app_name, "Candidate belongs to another app");
    let binary = field(&record, "binary")?;
    ensure!(!binary.is_empty() && Path::new(binary).file_name().and_then(|n| n.to_str()) == Some(binary),
        "Invalid executable name in candidate receipt");
    ensure!(fingerprint(&candidate(app_dir))? == field(&record, "sha256")?,
        "Candidate changed; build and validate again");
    Ok(record)
}

pub fn validate(target: &str) -> Result<()> {
    let workspace = targets::resolve(target)?;
    let _lock = lock(&workspace.root, false)?;
    for app in &workspace.apps {
        invalidate(&app.root)?;
    }
    let source = source_fingerprint(&workspace.root)?;
    for app in &workspace.apps {
        let record = read_candidate(&app.root, &app.name)?;
        ensure!(field(&record, "source")? == source, "Source changed since build; rebuild {}", app.name);
        quality_gates(&workspace.root, app)?;
        smoke_test(app, field(&record, "binary")?)?;
        ensure!(source_fingerprint(&workspace.root)? == source, "Source changed during validation");
        ensure!(read_candidate(&app.root, &app.name)? == record, "Candidate changed during validation");
        write_json(&proof(&app.root), &record)?;
        println!("Validated {}: {}", app.name, field(&record, "sha256")?);
    }
    Ok(())
}

/// Check candidate bytes and the successful validation receipt. No evaluation
/// of the mutable source tree is required for promotion of this exact release.
pub fn verified(app_dir: &Path, app_name: &str) -> Result<String> {
    let record = read_candidate(app_dir, app_name)?;
    ensure!(read_json(&proof(app_dir))? == record,
        "Candidate is not validated; run just validate {app_name}");
    Ok(field(&record, "sha256")?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fingerprint_detects_asset_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("asset.js");
        fs::write(&file, b"one")?;
        let first = fingerprint(dir.path())?;
        fs::write(&file, b"two")?;
        assert_ne!(first, fingerprint(dir.path())?);
        Ok(())
    }

    #[test]
    fn unvalidated_candidate_is_rejected() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let next = candidate(dir.path());
        fs::create_dir_all(next.join("bin"))?;
        fs::write(next.join("bin/moox"), b"binary")?;
        let value = json!({
            "app": "moox", "binary": "moox", "source": "not-used",
            "sha256": fingerprint(&next)?,
        });
        write_json(&receipt(dir.path()), &value)?;
        assert!(verified(dir.path(), "moox").is_err());
        write_json(&proof(dir.path()), &value)?;
        assert!(verified(dir.path(), "moox").is_ok());
        fs::write(next.join("bin/moox"), b"modified")?;
        assert!(verified(dir.path(), "moox").is_err());
        Ok(())
    }
}
```

**`xtask/systemd/moox-app@.service`**

```ini
# Copy to ~/.config/systemd/user/ after replacing /ABSOLUTE/PATH/moox.
# Production configuration and persistent data live outside the release.
[Unit]
Description=moox application %i

[Service]
Type=exec
WorkingDirectory=/ABSOLUTE/PATH/moox/apps/%i/live
ExecStart=/ABSOLUTE/PATH/moox/apps/%i/live/bin/%i
Environment=MOOX_APP=%i
Environment=MOOX_MODE=production
Environment=MOOX_WORKSPACE_DIR=/ABSOLUTE/PATH/moox
# Adjust PATH if Node.js/pnpm/just are installed elsewhere.
Environment=PATH=%h/.cargo/bin:%h/.local/bin:/usr/local/bin:/usr/bin:/bin
Environment=MOOX_RELEASE_DIR=/ABSOLUTE/PATH/moox/apps/%i/live
Environment=MOOX_DATA_DIR=/ABSOLUTE/PATH/moox/apps/%i/data
Environment=MOOX_RUNTIME_ENV_FILE=/ABSOLUTE/PATH/moox/apps/%i/runtime.env
Environment=MOOX_READY_FILE=/ABSOLUTE/PATH/moox/apps/%i/.runtime/ready.pid
TimeoutStartSec=45
TimeoutStopSec=30
KillMode=control-group
Restart=on-failure
RestartSec=2

[Install]
WantedBy=default.target
```

**`xtask/src/deploy/mod.rs`**

```rust
// The release format and readiness protocol are independent of the OS.
// Deployment is deliberately limited to the supported user-service managers.
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod common;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use common::{execute, promote};

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn execute(_target: &str) -> anyhow::Result<()> {
    anyhow::bail!("Self-deployment is currently supported on macOS and Linux only")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn promote(_app: &str, _fingerprint: &str) -> anyhow::Result<()> {
    anyhow::bail!("Self-deployment is currently supported on macOS and Linux only")
}
```

**`xtask/src/deploy/common.rs`**

```rust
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
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn app_directory(root: &Path, app: &str) -> Result<PathBuf> {
    ensure!(valid_name(app), "Invalid deployment target");
    let path = root.join("apps").join(app);
    ensure!(path.canonicalize()? == path, "Deployment app path must not be redirected");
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
    serde_json::to_writer_pretty(temporary.as_file_mut(), &json!({
        "app": app, "sha256": fingerprint, "state": state, "detail": detail,
    }))?;
    temporary.persist(status_file(root, app)).map_err(|error| error.error)?;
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
            ensure!(meta.is_dir() && !meta.file_type().is_symlink(),
                "Not a regular release directory: {}", path.display());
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
            ensure!(meta.is_file() && !meta.file_type().is_symlink() && meta.len() <= 32,
                "Invalid readiness file: {}", path.display());
            Ok(fs::read_to_string(path)?.trim().parse::<u32>().ok().filter(|pid| *pid != 0))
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
        ensure!(Instant::now() < deadline,
            "Application did not publish readiness for its managed PID within {:?}", policy.timeout);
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
    ensure!(!existing_directory(&rollback)?,
        "An interrupted deployment left rollback/; inspect and recover before retrying");
    let had_live = existing_directory(&live)?;
    let was_running = service.pid()?.is_some();
    ensure!(!was_running || had_live,
        "A running service has no live directory; inspect before deployment");
    prepare_runtime(app_dir)?;

    // Even an inactive/restarting registration must be stopped before swapping.
    // Do not move anything unless the service manager confirms it has stopped.
    if let Err(error) = service.stop() {
        // If a stop failed after terminating the old process, attempt to
        // restore it without moving any release directory. Never guess.
        if was_running && matches!(service.pid(), Ok(None))
            && let Err(restart) = service.stop().and_then(|_| start_ready(service, app_dir, policy))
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
        ensure!(dir.canonicalize()? == app.root.canonicalize()? && app.binary == app.name,
            "Deployment requires matching app folder, package and executable names");
        ensure!(!existing_directory(&dir.join("rollback"))?, "Interrupted deployment: {}", app.name);
        let digest = release::verified(&dir, &app.name)?;
        ensure!(release::candidate(&dir).join("bin").join(&app.name).is_file(),
            "Candidate executable missing");
        let service = Platform::new(&root, &dir, &app.name)?;
        service.check()?;
        service.prepare_job()?;
        jobs.push((app.name.clone(), digest, service));
    }

    for (app, digest, service) in jobs {
        // An immutable worker, separate from Cargo's target/ and from the
        // application service's process group, survives self-replacement.
        let snapshot = tempfile::Builder::new().prefix("deployer-")
            .tempdir_in(root.join(".xtask"))?;
        let worker = snapshot.path().join("xtask");
        fs::copy(std::env::current_exe()?, &worker)?;
        status(&root, &app, &digest, "queued", "Awaiting independent service-manager job")?;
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
    ensure!(snapshot.parent() == Some(root.join(".xtask").as_path())
        && snapshot.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("deployer-")),
        "Internal promotion must run from the detached worker snapshot");

    let attempt = (|| -> Result<()> {
        status(&root, app, expected, "running", "Checking validated candidate")?;
        let dir = app_directory(&root, app)?;
        ensure!(release::verified(&dir, app)? == expected,
            "Candidate changed after deployment was scheduled");
        ensure!(release::candidate(&dir).join("bin").join(app).is_file(),
            "Candidate executable missing");
        let service = Platform::new(&root, &dir, app)?;
        service.check()?;
        // A failed deployment must be explicitly revalidated before retrying.
        release::invalidate(&dir)?;
        switch(&service, &dir, Readiness::default())?;
        status(&root, app, expected, "succeeded", "New application reported readiness")?;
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
        fn pid(&self) -> Result<Option<u32>> { Ok(self.pid.get()) }
        fn stop(&self) -> Result<()> { self.pid.set(None); Ok(()) }
        fn start(&self) -> Result<()> {
            self.pid.set(Some(42));
            if !self.fail_next_ready.replace(false) {
                fs::write(&self.marker, "42\n")?;
            }
            Ok(())
        }
    }

    fn policy() -> Readiness {
        Readiness { timeout: Duration::from_millis(10), stable: Duration::ZERO, interval: Duration::from_millis(1) }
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
        let service = Mock { pid: Cell::new(Some(1)), fail_next_ready: Cell::new(false), marker: ready_file(dir.path()) };
        switch(&service, dir.path(), policy())?;
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "new");
        assert!(!dir.path().join("rollback").exists());
        assert_eq!(service.pid()?, Some(42));
        Ok(())
    }

    #[test]
    fn failed_readiness_restores_previous_release() -> Result<()> {
        let dir = fixture()?;
        let service = Mock { pid: Cell::new(Some(1)), fail_next_ready: Cell::new(true), marker: ready_file(dir.path()) };
        // A stale marker is not allowed to authorize the new process.
        fs::write(&service.marker, "42")?;
        assert!(switch(&service, dir.path(), policy()).is_err());
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "old");
        assert_eq!(fs::read_to_string(release::candidate(dir.path()).join("version"))?, "new");
        assert_eq!(service.pid()?, Some(42));
        Ok(())
    }

    #[test]
    fn first_deployment_starts_without_rollback() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::create_dir_all(release::candidate(dir.path()))?;
        fs::write(release::candidate(dir.path()).join("version"), "first")?;
        let service = Mock { pid: Cell::new(None), fail_next_ready: Cell::new(false), marker: ready_file(dir.path()) };
        switch(&service, dir.path(), policy())?;
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "first");
        assert!(!dir.path().join("rollback").exists());
        Ok(())
    }

    #[test]
    fn inactive_live_is_preserved_if_candidate_fails() -> Result<()> {
        let dir = fixture()?;
        let service = Mock { pid: Cell::new(None), fail_next_ready: Cell::new(true), marker: ready_file(dir.path()) };
        assert!(switch(&service, dir.path(), policy()).is_err());
        assert_eq!(fs::read_to_string(dir.path().join("live/version"))?, "old");
        assert!(service.pid()?.is_none());
        Ok(())
    }

    #[test]
    fn readiness_must_match_managed_pid() -> Result<()> {
        let dir = fixture()?;
        let service = Mock { pid: Cell::new(Some(42)), fail_next_ready: Cell::new(false), marker: ready_file(dir.path()) };
        fs::write(&service.marker, "41")?;
        assert!(wait_ready(&service, dir.path(), policy()).is_err());
        fs::write(&service.marker, "42")?;
        wait_ready(&service, dir.path(), policy())?;
        Ok(())
    }
}
```

**`xtask/src/deploy/macos.rs`**

```rust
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
    let entries: Vec<_> = text.lines().filter_map(|line| {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        let (key, value) = trimmed.split_once(" = ")?;
        if indent == 0 { return None; }
        Some((indent, key, value.trim()))
    }).collect();
    let level = entries.iter().map(|(indent, _, _)| *indent).min()
        .context("Unexpected launchctl print output")?;
    let field = |key: &str| entries.iter()
        .find(|(indent, name, _)| *indent == level && *name == key)
        .map(|(_, _, value)| *value);
    let program = PathBuf::from(field("program").context("launchd did not expose a program path")?.trim_matches('"'));
    ensure!(program.is_absolute(), "Unexpected launchd program path");
    let pid = field("pid").map(|pid| pid.parse::<u32>()).transpose()
        .context("Unexpected launchd PID")?.filter(|pid| *pid != 0);
    // If launchd says the app is running without a recognizable PID, do not
    // proceed as if it were stopped.
    ensure!(field("state") != Some("running") || pid.is_some(),
        "launchd reports a running job without a PID");
    Ok(JobInfo { program, pid })
}

fn launchctl() -> Command {
    let mut command = Command::new("/bin/launchctl");
    command.env("LC_ALL", "C");
    command
}

fn launch_info(target: &str) -> Result<Option<JobInfo>> {
    let output = launchctl().args(["print", target]).output()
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
    let status = launchctl().args(["bootout", target]).status()
        .with_context(|| format!("Unload launchd job {target}"))?;
    ensure!(status.success(), "launchctl bootout {target} failed");
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        // bootout may return before the former process has fully terminated.
        // Signal 0 checks existence; it does not send a terminating signal.
        let alive = if let Some(pid) = pid {
            Command::new("/bin/kill").args(["-0", &pid.to_string()])
                .stdout(Stdio::null()).stderr(Stdio::null()).status()
                .context("Check former launchd process")?.success()
        } else {
            false
        };
        if !alive && launch_info(target)?.is_none() {
            return Ok(());
        }
        ensure!(Instant::now() < deadline, "launchd job {target} did not stop");
        thread::sleep(Duration::from_millis(200));
    }
}

fn bootstrap(domain: &str, plist: &Path) -> Result<()> {
    let status = launchctl().args(["bootstrap", domain]).arg(plist).status()
        .with_context(|| format!("Bootstrap {}", plist.display()))?;
    ensure!(status.success(), "launchctl bootstrap failed: {}", plist.display());
    Ok(())
}

impl Platform {
    pub(super) fn new(root: &Path, app_dir: &Path, app: &str) -> Result<Self> {
        let output = Command::new("/usr/bin/id").arg("-u").output()?;
        ensure!(output.status.success(), "Cannot determine current macOS user");
        let uid: u32 = std::str::from_utf8(&output.stdout)?.trim().parse()?;
        ensure!(uid != 0, "Use a logged-in macOS user, not sudo/root");
        let domain = format!("gui/{uid}");
        let result = launchctl().args(["print", &domain])
            .stdout(Stdio::null()).stderr(Stdio::null()).status()?;
        ensure!(result.success(), "No accessible launchd GUI domain {domain}; log into macOS first");
        Ok(Self { root: root.into(), app_dir: app_dir.into(), app: app.into(), domain })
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
            ensure!(info.program == self.application_program(),
                "The launchd label {} is already used by another installation", self.label());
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
            ensure!(folder.parent() == Some(self.root.join(".xtask").as_path())
                && folder.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("deployer-")),
                "Deployment label is already used by another workspace");
            ensure!(info.pid.is_none(), "A deployment worker is still running");
            let previous: serde_json::Value = serde_json::from_slice(
                &fs::read(status_file(&self.root, &self.app)).context("Read previous deployment status")?,
            )?;
            ensure!(matches!(previous.get("state").and_then(|v| v.as_str()), Some("succeeded" | "failed")),
                "Previous job has no terminal status; inspect it before unloading");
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
            environment: BTreeMap::from([("PATH".into(), std::env::var("PATH").context("Missing toolchain PATH")?)]),
            keep_alive: false,
            stdout: self.root.join(".xtask").join(format!("deploy-{}.log", self.app)),
            stderr: self.root.join(".xtask").join(format!("deploy-{}.err.log", self.app)),
        }.write(&path)?;
        bootstrap(&self.domain, &path)
    }

    pub(super) fn job_hint(&self) -> String {
        format!("launchctl print {}; logs: .xtask/deploy-{}.log and .err.log",
            self.job_target(), self.app)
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
        ensure!(self.application_info()?.is_none(), "Application service is still registered");
        let config_dir = self.root.join(".xtask/launchd");
        fs::create_dir_all(&config_dir)?;
        let plist = config_dir.join(format!("{}.plist", self.label()));
        let mut environment = BTreeMap::new();
        environment.insert("MOOX_APP".into(), self.app.clone());
        environment.insert("MOOX_MODE".into(), "production".into());
        environment.insert("MOOX_WORKSPACE_DIR".into(), path_string(&self.root)?);
        environment.insert("PATH".into(), std::env::var("PATH").context("Missing toolchain PATH")?);
        for (name, path) in [
            ("MOOX_RELEASE_DIR", self.app_dir.join("live")),
            ("MOOX_DATA_DIR", self.app_dir.join("data")),
            ("MOOX_READY_FILE", ready_file(&self.app_dir)),
            ("MOOX_RUNTIME_ENV_FILE", self.app_dir.join("runtime.env")),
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
        }.write(&plist)?;
        bootstrap(&self.domain, &plist)
    }
}

fn path_string(path: &Path) -> Result<String> {
    Ok(path.to_str().context("Non-UTF-8 launchd path")?.to_owned())
}

fn xml(value: &str) -> Result<String> {
    ensure!(!value.chars().any(char::is_control), "Control character in launchd plist value");
    Ok(value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&apos;"))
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
        plist.push_str(if self.keep_alive { "<key>KeepAlive</key><true/>\n" }
            else { "<key>KeepAlive</key><false/>\n" });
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
        let status = Command::new("/usr/bin/plutil").arg("-lint").arg(path).status()?;
        ensure!(status.success(), "Generated launchd plist is invalid: {}", path.display());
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
        assert!(parse_job_info("job = {\n\tstate = not running\n\tprogram = /tmp/xtask\n}").unwrap().pid.is_none());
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
        }.write(&path)?;
        assert!(fs::read_to_string(path)?.contains("A &amp; B"));
        Ok(())
    }

    #[test]
    fn escapes_xml_values() -> Result<()> {
        assert_eq!(xml("A & B <x> \"quote\" 'apostrophe'")?,
            "A &amp; B &lt;x&gt; &quot;quote&quot; &apos;apostrophe&apos;");
        assert!(xml("invalid\0").is_err());
        Ok(())
    }
}
```

**`xtask/src/deploy/linux.rs`**

```rust
use super::common::{Service, ready_file};
use anyhow::{Context, Result, ensure};
use std::{path::{Path, PathBuf}, process::Command};

pub(super) struct Platform {
    root: PathBuf,
    app_dir: PathBuf,
    app: String,
}

impl Platform {
    pub(super) fn new(root: &Path, app_dir: &Path, app: &str) -> Result<Self> {
        Ok(Self { root: root.into(), app_dir: app_dir.into(), app: app.into() })
    }

    fn unit(&self) -> String {
        format!("moox-app@{}.service", self.app)
    }

    fn job(&self) -> String {
        format!("moox-deploy-{}.service", self.app)
    }

    fn property(&self, property: &str) -> Result<String> {
        let output = Command::new("systemctl")
            .args(["--user", "show", "--all", "--value", "--property", property, &self.unit()])
            .output().context("Query systemd user service")?;
        ensure!(output.status.success(), "Cannot query {}", self.unit());
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    }

    fn action(&self, action: &str) -> Result<()> {
        let status = Command::new("systemctl")
            .args(["--user", action, &self.unit()]).status()?;
        ensure!(status.success(), "systemctl {action} {} failed", self.unit());
        Ok(())
    }

    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.property("LoadState")? == "loaded", "Install {} first", self.unit());
        ensure!(self.property("Type")? == "exec", "{} must use Type=exec (updated template)", self.unit());
        let live = self.app_dir.join("live");
        let binary = live.join("bin").join(&self.app);
        let expected = live.to_str().context("Non-UTF-8 live path")?;
        let binary = binary.to_str().context("Non-UTF-8 executable path")?;
        ensure!(!binary.chars().any(char::is_whitespace),
            "Use a deployment path without whitespace for the systemd template");
        ensure!(self.property("WorkingDirectory")? == expected, "{} must run from {expected}", self.unit());
        ensure!(self.property("ExecStart")?.contains(&format!("path={binary} ;")),
            "{} must execute {binary}", self.unit());
        ensure!(self.property("Environment")?.contains(&format!("MOOX_READY_FILE={}", ready_file(&self.app_dir).display())),
            "{} needs the updated portable readiness environment", self.unit());
        ensure!(self.property("TimeoutStartUSec")? != "infinity" && self.property("TimeoutStopUSec")? != "infinity",
            "{} needs bounded start/stop timeouts", self.unit());
        ensure!(self.property("KillMode")? == "control-group", "{} must use KillMode=control-group", self.unit());
        Ok(())
    }

    pub(super) fn prepare_job(&self) -> Result<()> {
        // The fixed transient unit name prevents overlapping jobs.
        Ok(())
    }

    pub(super) fn schedule(&self, worker: &Path, fingerprint: &str) -> Result<()> {
        let status = Command::new("systemd-run").current_dir(&self.root)
            .args(["--user", "--collect", "--service-type=exec", "--unit"])
            .arg(self.job())
            .arg("--working-directory").arg(&self.root)
            .arg(worker)
            .args(["promote", &self.app, fingerprint])
            .status().context("Start independent systemd worker")?;
        ensure!(status.success(), "systemd-run failed");
        Ok(())
    }

    pub(super) fn job_hint(&self) -> String {
        format!("journalctl --user -u {}", self.job())
    }
}

impl Service for Platform {
    fn pid(&self) -> Result<Option<u32>> {
        let pid: u32 = self.property("MainPID")?.parse().context("Invalid systemd MainPID")?;
        Ok(Some(pid).filter(|pid| *pid != 0))
    }

    fn stop(&self) -> Result<()> {
        self.action("stop")?;
        ensure!(matches!(self.property("ActiveState")?.as_str(), "inactive" | "failed")
            && self.pid()?.is_none(), "{} did not stop", self.unit());
        Ok(())
    }

    fn start(&self) -> Result<()> {
        self.action("start")
    }
}
```

**`xtask/integration/readiness.rs`**

```rust
// Copy this small helper into moox-core or the application's runtime module.
// Call only after all services are ready, in the non-forking main process.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn signal_ready() -> io::Result<()> {
    let Some(path) = env::var_os("MOOX_READY_FILE") else {
        return Ok(()); // Local dev, validation and manually started apps.
    };
    let path = PathBuf::from(path);
    let pid = std::process::id();
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?.as_nanos();
    let temporary = path.with_extension(format!("{pid}-{nonce}.tmp"));
    let result = (|| {
        let mut file = fs::OpenOptions::new().create_new(true).write(true).open(&temporary)?;
        writeln!(file, "{pid}")?;
        drop(file);
        // Same-directory rename publishes the completed marker atomically
        // on the supported deployment platforms (macOS and Linux).
        fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
```

**`xtask/integration/fixture/Cargo.toml`**

```toml
# Copy this directory to apps/deploy-fixture before using it.
[package]
name = "deploy-fixture"
version = "0.1.0"
edition.workspace = true
publish = false
```

**`xtask/integration/fixture/src/main.rs`**

```rust
// Disposable integration fixture, NOT the production moox application.
#[path = "../../../xtask/integration/readiness.rs"]
mod readiness;

use std::{
    env, fs, io,
    path::PathBuf,
    process::Command,
    thread,
    time::Duration,
};

// For a rollback drill, change this to false and rebuild/validate.
// The previously running release still has REPORT_READY=true.
const REPORT_READY: bool = true;

fn main() -> io::Result<()> {
    if env::args().any(|arg| arg == "--moox-validate") {
        assert!(matches!(env::var("MOOX_MODE").as_deref(), Ok("validation")));
        let data = PathBuf::from(env::var_os("MOOX_DATA_DIR")
            .ok_or_else(|| io::Error::other("Missing test data directory"))?);
        fs::write(data.join("smoke-test"), "ok")?;
        println!("MOOX_VALIDATION_OK");
        return Ok(());
    }

    if REPORT_READY {
        readiness::signal_ready()?;
    }
    println!("Fixture PID {}, reports readiness: {REPORT_READY}", std::process::id());

    // Optional manual self-replacement drill: create the trigger only after
    // building and validating a new candidate. The existing app itself
    // invokes just deploy; the independent worker must survive its exit.
    let trigger = env::var_os("MOOX_DATA_DIR")
        .map(PathBuf::from).map(|path| path.join("request-deploy"));
    loop {
        if let Some(trigger) = &trigger
            && trigger.is_file()
        {
            fs::remove_file(trigger)?;
            let workspace = env::var_os("MOOX_WORKSPACE_DIR")
                .ok_or_else(|| io::Error::other("Missing workspace path"))?;
            let result = Command::new("just").current_dir(workspace)
                .args(["deploy", "deploy-fixture"]).status();
            eprintln!("Fixture self-deployment submission: {result:?}");
        }
        thread::sleep(Duration::from_millis(250));
    }
}
```

## Implementation Notes

### Build and development

```sh
just build
just build moox
just build datio
just build datio-worker
just validate datio-worker
# macOS/launchd or Linux/systemd, after implementing the app contracts:
just deploy datio-worker
just dev moox
just dev datio
just run laraverse
just verify
```

An exact app name takes precedence over a suite. Otherwise a suite selects the names with the matching hyphen-prefixed name (e.g. `datio-*`). Unknown targets fail.

`build` resolves the selected application packages using Cargo metadata and follows the normal dependency edges to local moox modules. It selects only enabled frontend packages and their pnpm workspace dependencies, builds their assets, then compiles each selected binary. The generated module manifest is app-specific. Shared frontend packages may be built again for another app. A successful release build stages the application executable and the frontend output in an app-specific candidate directory. The running release is never built in place.

Cargo metadata represents the workspace feature graph, not the exact per-invocation compilation graph. Optional features unified through another workspace member and target-specific dependencies can lead to conservative extra module selections. Per-app feature/platform-specific composition is not implemented. The current contract is the native local-path monorepo, not registry-installed UI packages.

### Fullstack module contract

For each local crate:

```toml
[package.metadata.moox]
rest = true
admin = true
website = true
```

Unknown or missing flags are disabled by default (non-moox crates are not UI modules). An admin module needs `admin/package.json`. A website module needs a `website/` directory, but may be templates-only without npm. The frontends are independent consumers of REST/SSE; website HTML rendering is Rust-native. Dynamic module activation, application-specific overrides and external package distribution are outside this first implementation.

`xtask` writes `modules.json` inside each app build output before building and exposes these environment variables to the frontend build scripts, Cargo builds and managed app processes:

| Variable | Meaning |
| --- | --- |
| `MOOX_APP` | Selected application Cargo package name |
| `MOOX_MODULES_FILE` | Absolute path to generated module manifest |
| `MOOX_BUILD_DIR` | Application-specific generated output directory (temporary for release builds) |
| `MOOX_RELEASE_DIR` | Relocated candidate or live release directory at runtime |
| `MOOX_DATA_DIR` | Application-owned persistent data directory, or disposable validation data |
| `MOOX_MODE` | Explicit production or validation mode where applicable |
| `MOOX_WORKSPACE_DIR` | Repository root for the production moox AI harness |
| `MOOX_READY_FILE` | Per-app native process readiness marker (production only) |
| `MOOX_RUNTIME_ENV_FILE` | Optional production configuration file outside the release, loaded by the app |

The manifest contains the names, local source directories, REST flags and optional admin/website directory paths for the selected moox modules. With an enabled module, its package can implement `build` and, for an actual dev host, `dev` scripts. Source-only packages may have neither. A Vite composition host must consume the manifest, generate or import the module registry, build the shared Admin SPA and optionally produce website JS/CSS. Set application-specific output paths and ports (including Vite `strictPort`) in its configuration. The backend must register modules, serve or embed the resulting assets, and configure its own React HMR URLs. If a Rust build script embeds assets, it must emit the corresponding `cargo:rerun-if-changed` and `cargo:rerun-if-env-changed` directives.

This explicit handoff is not an implemented Vite composition host, REST registration mechanism or template engine. The deployment mechanism is implemented in xtask, but the app must honor the runtime contracts below. No application/UI source was supplied with the concept document, so xtask cannot infer the UI entry point or bundler configuration. Build errors in declared build scripts are fatal; absent scripts are allowed for source-only packages.

### Dev and run

- `dev` compiles the chosen apps and starts their binaries from temporary copies, so Cargo can replace the original binaries (including on Windows).
- `notify` watches selected local Rust application/dependency source paths and website templates. Changes are debounced and all selected apps are rebuilt. Cargo build-dependencies are watched but are not registered as runtime UI modules. New custom source directories beyond the conventional paths need an additional watch rule.
- JS/TS and CSS edits are left to the package's own Vite dev process; pnpm starts only selected packages declaring a `dev` script. Source-only frontend libraries are handled by the composition host. If no Vite host is configured there is no HMR for those assets.
- A failed compilation keeps existing backend processes running; a successful compile stops them and starts the new ones. The dev supervisor does not perform health-checked release promotion. If a new process fails to start it is reported. Concurrent xtask sessions for the same app are not supported.
- `run` builds in release mode and launches the selected binaries in their app directories. Configure independent ports, databases, secrets and environment per app before running a suite/all apps. Ctrl-C terminates supervised process groups. These are local development commands, not a production service manager.
- Copies assume self-contained Rust executables plus normal OS dependencies. Additional native DLLs or external frontend assets need app-specific distribution support.

### Local routing with Laravel Herd (optional, macOS)

Run **one command from the monorepo root**. Herd provides DNS, trusted TLS and reverse proxies; xtask owns the development processes and HMR supervision. Do not separately start individual dev servers or use `herd link` / Herd-managed Rust processes for these same domains.

```sh
just herd-setup                # configure HTTPS and develop all existing apps
just herd-setup moox           # configure and develop moox only
just herd-setup datio          # configure and develop the Datio suite
just herd-setup datio-api      # configure and develop one app
```

These are alternative invocations, not a sequence. Stop a running dev session before starting a new one. Like `just dev`, the command stays in the foreground with build logs and file watching. Ctrl-C stops the supervised backend and Vite processes; Herd retains its domain/certificate configuration. Repeat the same command to develop again. There is no separate terminal or directory per app. Herd must be installed and running on the Mac; the first certificate creation may require macOS permission approval.

```text
just herd-setup [target]
    └── xtask
        ├── discover actual Cargo apps matching the target
        ├── resolve domain and port for each HTTP app
        ├── check port availability and explicit Herd links/proxies
        ├── register or secure the Herd proxies
        └── dev supervisor
            ├── Rust process(es)
            ├── Vite process(es), if declared
            └── Rust/template file watcher
```

The proposed local port convention is explicit and independent of generated builds:

| App | HTTPS domain | HTTP bind |
| --- | --- | --- |
| moox | moox.test | 127.0.0.1:8100 |
| laraverse | laraverse.test | 127.0.0.1:8101 |
| datio-central | central.datio.test | 127.0.0.1:8102 |
| datio-api | api.datio.test | 127.0.0.1:8103 |
| datio-web | datio.test | 127.0.0.1:8104 |
| datio-worker | None | No HTTP listener required |

Only selected apps that actually exist in the Cargo workspace are considered. Worker apps are started without an HTTP route. New apps without a conventional route are also started without a proxy unless their `Cargo.toml` declares a route:

```toml
[package.metadata.moox.herd]
domain = "alf-mx"
port = 8120
```

The domain name omits Herd's default `.test` suffix. Alternatively set `herd = false` under `[package.metadata.moox]` to disable a conventional HTTP route. This integration assumes Herd's default `.test` TLD. Changes to app selection or routes require restarting the `herd-setup` session.

There is no need to edit `APP_URL`, `SERVER_HOST` or `SERVER_PORT` separately in every app. xtask passes Laravel Rust's native settings as process environment variables to each selected HTTP app and its Vite dev scripts, overriding any corresponding values in its local `.env`. For moox before the first live release, these are:

```dotenv
APP_URL=https://moox.test
SERVER_HOST=127.0.0.1
SERVER_PORT=8100
```

Rust continues to serve plain HTTP on loopback; Herd terminates TLS. The application must honor these Laravel Rust server settings. Other settings, including database credentials, stay in the app's local `.env`. xtask runs each backend from its app directory; it preserves those files, does not create database credentials, and does not automatically run migrations. Run `just migrate moox` (or another app name) from the root when database migrations are needed. Plain `just dev` / `just run` without Herd continue to use app configuration as before. Production deployment instead loads the configured `runtime.env` under the application contract, and validation uses isolated configuration.

The setup detects the `--secure` option in the installed Herd proxy help; if present, it uses `herd proxy <domain> <upstream> --secure`. Otherwise it uses the documented separate `herd proxy` and `herd secure <domain>` commands. It checks the resulting proxy and certificate tables and reuses an existing matching secure proxy. The commands in the integration expect the human-readable pipe-delimited Herd CLI tables; this needs verification against the installed Herd version. Port conflicts, matching explicit site links and a proxy with a different/unknown upstream are reported before configuration changes. No unlink or unproxy is performed automatically. Choose free names, particularly if moox PHP uses a parked site under the same name; implicit parked-site collisions are not comprehensively detected. If a partial setup fails, inspect the existing routes with `just herd-status` before retrying.

After registration, compilation can take a moment. The supervisor reports reachable HTTP listeners (or a startup timeout) after each build and probes the public HTTPS URL with the macOS curl command, without bypassing certificate verification. It distinguishes a reported gateway error from another HTTP 5xx and prints application/proxy troubleshooting information. These are startup diagnostics, not a full application health check. Application errors such as a PostgreSQL connection or migration failure still need to be fixed in the app. Vite HMR/HTTPS configuration and SSE proxy buffering must also be verified on a real Mac. The build-time frontend composition must use relative URLs or consume application routing settings at runtime; setting the Vite dev process environment does not automatically implement HMR URLs.

By default, keep website, admin and REST on the same origin (for example `https://moox.test/`, `/admin`, `/api/...`). Optionally register aliases with `just herd-aliases` for the default moox listener, or `just herd-proxy <name> <port>` for another local HTTPS proxy (the manual proxy recipe requires the `--secure` option). These aliases alone do not turn `/` into the admin or REST endpoint; host-based dispatch or redirects are an application concern.

For Self-Evolving Architecture, once an app has a `live/` or `rollback/` directory, the setup automatically uses a separate development domain with `-dev` appended to the name and a port offset of 10. Thus moox's stable harness can retain `moox.test:8100` while the mutable application uses `https://moox-dev.test` with HTTP upstream port 8110. This does not automatically configure the production service's `runtime.env` or create a missing stable proxy. Stop the initial dev session before the first live promotion; never run setup concurrently with a deployment. Promotion preserves the stable domain. The dev route and its port are not used in release builds, validation or deployment.

```sh
just herd-status                  # proxies, explicit links and certificates
just herd-secure moox              # optional standalone repair
just herd-unsecure moox            # optional standalone change
just herd-unproxy moox             # explicitly remove one proxy
```

Herd remains optional and macOS-only in this sample. On Linux use the same `just dev [target]` without Herd. There is no additional mandatory dependency and no globally installed xtask. The Herd integration source includes unit tests for route defaults, worker exclusion, custom domains, isolated development addresses, exact site matching and process environment settings. The Rust toolchain and Herd are not available in the authoring environment, so these tests and the real CLI table/TLS behavior have not been executed. Run `cargo test --locked -p xtask` and then `just herd-setup moox` on macOS first.

References: [Herd proxy CLI](https://herd.laravel.com/docs/macos/advanced-usage/herd-cli#herd-proxy), [Herd TLS CLI](https://herd.laravel.com/docs/macos/sites/securing-sites), [Laravel Rust deployment / server settings](https://laravel.com/rust/docs/deployment), [Laravel Rust configuration](https://laravel.com/rust/docs/main/configuration).

### Self-Evolving Architecture

```text
Developer / moox AI
         │
         ▼
       xtask
         │
         ├── build    → isolated release candidate
         ├── validate → quality gates + candidate smoke test
         └── deploy   → independent job → live app
```

The same commands are used by the human developer and by moox AI:

```sh
just build moox
just validate moox
just deploy moox
```

All three accept `all`, suite names and individual app names. No tag, package publication or commit is needed. A Git repository with valid committed lockfiles and the generated-directory ignore rules is expected. The source fingerprint includes tracked and non-ignored untracked files, so do not track generated outputs, runtime secrets, databases or caches. Git submodules and symlinked source entries are not supported by this first fingerprint implementation.

#### Build, validation and promotion

| Stage | Responsibility |
| --- | --- |
| Build | Build the selected frontend packages, compile the Rust app and stage the executable and assets in a temporary directory. Replace the previous development candidate only on successful staging. Record the source fingerprint and SHA-256 release fingerprint. Invalidate previous validation on each build attempt. |
| Validate | Require an unchanged source fingerprint, run formatting, release Clippy and Rust tests for the app, its local dependencies and xtask; run selected frontend typecheck/lint/test scripts when declared. Boot the exact release candidate in a disposable validation environment and require a positive acknowledgement. Recheck both fingerprints and record validation. |
| Deploy | Check that the release still matches its successful validation receipt. Queue a separate user-service-manager job (launchd on macOS, systemd on Linux), independently of the app being replaced. The worker rechecks the exact fingerprint, stops the old service, swaps directories, starts the new service and waits for readiness. |

Source identity is deliberately conservative across the monorepo. Editing another app before validation may require a new build, but a successfully validated, unchanged candidate can be deployed even after the mutable source tree advances. This is a local consistency check rather than a hermetic build or a security boundary: do not modify sources during builds/tests, and treat build scripts, toolchain and application code as trusted.

```text
apps/moox/
├── Cargo.toml
├── src/
├── build/
│   ├── candidate/
│   │   ├── bin/moox
│   │   ├── modules.json
│   │   └── ...
│   ├── candidate.json
│   └── validated.json
├── live/
├── rollback/       (temporary, only during promotion)
├── data/
├── .runtime/       (readiness and macOS process logs)
└── runtime.env
```

Only source is tracked. The release tree must be relocatable and self-contained: embed the frontend assets/templates in the binary or write all external runtime assets into the supplied `MOOX_BUILD_DIR` at build time. The app reads external assets relative to `MOOX_RELEASE_DIR` at runtime. Do not retain absolute staging paths or resolve assets from mutable crate directories in production. `modules.json` is a build-time composition handoff, not permission to load the mutable source tree at runtime. Rust builds must track build-environment and asset changes with Cargo rerun directives. Build/validation scripts must not mutate the existing live release or change the candidate while it is being validated.

#### Application contract: validation

Each executable must implement `--moox-validate`:

1. Boot the real application in explicit validation mode using temporary configuration, isolated ports (or no external listeners), disposable data and test-only services.
2. Check startup, module registration, required resources/assets and application-specific smoke tests.
3. Print exactly `MOOX_VALIDATION_OK` on its own line **only after success**, then exit with code 0. Exit nonzero on any failure.

xtask starts that exact candidate binary with a 60-second timeout, clears inherited environment variables (except the Windows OS directory), sets `MOOX_MODE=validation`, passes the candidate path as `MOOX_RELEASE_DIR` and uses a disposable `MOOX_DATA_DIR` and working directory. This is not a network or filesystem sandbox; the application must not load production credentials, connect to production databases/queues or run destructive migrations in validation mode. The same applies to application test suites.

No Laravel Rust application code was supplied. The actual smoke-test behavior must be implemented by the applications. Without the positive smoke-test acknowledgement, validation fails and deployment is blocked.

#### Portable readiness contract

The build candidate smoke test and live application readiness are two separate gates. The same production readiness contract is used on macOS and Linux, including non-HTTP workers. The app:

- Runs in the foreground as the service manager's main process (no double-fork or daemonization).
- Uses `MOOX_RELEASE_DIR` for the relocatable runtime assets, `MOOX_DATA_DIR` for durable state, and optionally loads the production-only `runtime.env` file indicated by `MOOX_RUNTIME_ENV_FILE`. The app, not the OS service manager, interprets that file on both platforms. Do not load it during validation.
- After startup and application-specific readiness checks, atomically writes its own positive decimal process ID and a newline to the path in `MOOX_READY_FILE`.
- Handles normal shutdown signals, draining in-flight work within the service manager's stop timeout.

The small, dependency-free helper in `xtask/integration/readiness.rs` can be moved into moox-core and called after the application is ready:

```rust
signal_ready()?;
```

The helper is a reference integration, not linked to the missing application code. xtask deletes the old marker before each start, waits for up to 45 seconds for a fresh marker matching the **current managed main PID**, and requires the same ready PID to remain stable for two seconds. A stale PID or a process that merely started successfully is insufficient. This protocol requires neither HTTP nor systemd's `sd_notify`; it is not a continuous liveness monitor or a security boundary. A candidate that cannot satisfy it is restored to the candidate directory and the prior live release is recovered as described below.

#### Deployment adapters

```text
xtask/src/deploy/
├── mod.rs       # native platform dispatch; unsupported-OS guard
├── common.rs    # status, cutover, readiness and recovery
├── macos.rs     # launchd user agents
└── linux.rs     # systemd user services
```

| Platform | Build / Validate / Dev | Self-Deployment |
| --- | --- | --- |
| macOS | Supported by design | launchd, logged-in graphical user |
| Linux | Supported by design | systemd user manager |
| Windows | Retained, not validated here | Explicitly not supported |

There is no globally installed moox supervisor. The app folder, Cargo package and native Unix binary name must match. Both adapters run the application as the repository owner, not root. The live working directory is the release directory; moox AI uses the explicitly provided `MOOX_WORKSPACE_DIR` as the working directory for its build commands.

##### macOS: launchd

Install the regular project toolchain and ensure the invoking terminal's PATH contains Rust/Cargo, Homebrew/pnpm and just. No additional service package, manual plist installation or sudo is required for the initial local deployment. Run from a logged-in macOS GUI session:

```sh
just build moox
just validate moox
just deploy moox
```

xtask automatically generates a LaunchAgent in `.xtask/launchd/com.moox.app.moox.plist`, uses the user domain `gui/$(id -u)`, validates the plist with the native `plutil -lint`, and bootstraps the service with `launchctl`. A separate one-shot agent, `com.moox.deploy.moox`, runs the detached deployment worker. Deployment and app agents have separate labels and process groups. xtask forwards the invoking PATH through the worker to the generated application agent, so moox AI can invoke the same toolchain later.

The generated application agent remains loaded for the current graphical login session, with automatic restart while loaded. After a successful deployment, optionally copy its generated plist to `~/Library/LaunchAgents/` if the application should automatically load at subsequent logins. Re-copy it if the generated configuration changes; xtask does not manage files in that user directory automatically. Without that optional installation, start the retained live release after a new login using:

```sh
launchctl bootstrap "gui/$(id -u)" "$PWD/.xtask/launchd/com.moox.app.moox.plist"
```

Inspect the deployment and app:

```sh
cat .xtask/deploy-moox.json
launchctl print "gui/$(id -u)/com.moox.app.moox"
launchctl print "gui/$(id -u)/com.moox.deploy.moox"
tail -n 100 .xtask/deploy-moox.log
tail -n 100 apps/moox/.runtime/stderr.log
```

An idle, completed one-shot agent is unloaded automatically before another deployment. If its worker was interrupted and has no terminal status, inspect the log, service state and the live/rollback directories before manually unloading it using `launchctl bootout "gui/$(id -u)/com.moox.deploy.moox"`. Never unload a running promotion worker merely to retry, nor deploy from two checkouts with the same app service label simultaneously. The launchd adapter uses the top-level program and PID fields of `launchctl print` (an OS diagnostic format, not a versioned API); unrecognized output fails closed and needs validation on your target macOS release. Headless LaunchDaemons/system-domain installation is not implemented.

##### Linux: systemd

For the first deployment, adapt the included `xtask/systemd/moox-app@.service` template by replacing `/ABSOLUTE/PATH/moox` with the absolute repository path (without whitespace). Install it as `~/.config/systemd/user/moox-app@.service`, adjust its toolchain PATH for your installation, and run:

```sh
systemctl --user daemon-reload
just build moox
just validate moox
just deploy moox
```

The supplied unit uses `Type=exec` (not `Type=notify`), bounded start/stop timeouts and the portable readiness marker. Replace any previous notify-based template before using this version. Use a user-service manager that is available to moox AI, including when no interactive login is present. If desired, enable the unit for subsequent boots **after a successful deployment** with `systemctl --user enable moox-app@moox.service`.

On Linux, xtask submits the detached worker as a transient service via `systemd-run --user`. Inspect the result:

```sh
cat .xtask/deploy-moox.json
journalctl --user -u moox-deploy-moox.service
systemctl --user status moox-app@moox.service
```

##### Shared asynchronous lifecycle

Deployment is asynchronous by design. xtask copies its own executable into an ignored temporary worker directory and the native service manager owns the worker independently of the app being replaced. The app can exit or be stopped without terminating this worker. A successful CLI exit means the submission was accepted, not that the new release is already live.

The shared status file records the candidate fingerprint and queued/running/succeeded/failed state. Native service state and logs remain authoritative if the worker itself is interrupted. Stop local `just dev` / `just run` sessions for the same target before deploying, so they cannot occupy its production ports.

Build, validation and promotion serialize via an OS file lock in the workspace (Rust 1.89+). The worker repeats candidate fingerprint verification after acquiring that lock. An app or suite deployment preflights every requested target, then promotes apps independently; it is not an atomic multi-app transaction. API compatibility between applications is still required.

#### Temporary recovery

The old release stays in `live/` throughout the build and validation. Only after successful validation does the deployment worker stop the live service, move its directory to `rollback/`, move the candidate into `live/` and start it. The worker checks the portable readiness marker and an initial two-second stable-PID window. On startup failure it stops the candidate, moves it out of live, restores the previous release and attempts to restart it if it had been running. On success the previous release is discarded. There is a brief interruption during cutover; zero-downtime switching is not implemented.

If a power loss, kill, I/O error or failed recovery leaves `rollback/` behind, the next deployment deliberately refuses to overwrite it. Inspect the journal and restore the correct release before retrying. This is not a crash-transactional deployment or long-term release-history system. Database migrations must be explicitly managed; no automatic production migration or database rollback occurs. Both releases must support the current persistent database schema during cutover.

This is why the stable service and independent worker cannot share the same process group or service label. **moox AI decides when to evolve; xtask builds, validates and replaces.** A syntax error, failed gate or failed smoke test cannot authorize a new deployment through the normal command path.

### Cleanup

Stop running development processes before cleaning. `clean` removes app build directories and crate dist directories, then the just recipe runs Cargo clean. `clean-cache` only clears the conventional `apps/<app>/cache/html/` (future website cache); `clean-all` adds the corresponding node_modules directories. The tool does not delete database files, application data, backups, recovery directories, the deployment journal or production live deployments. A successful deployment removes only its own temporary rollback copy. Do not run clean/update or edit source concurrently with a deployment or build. Never put persistent data inside a generated directory. The cleanup convention does not discover arbitrary custom Vite output or cache locations.

### Verification

#### Disposable native deployment fixture

The archive includes `xtask/integration/fixture/` for exercising the actual service managers before moox AI exists. Copy it into the monorepo as a temporary app (do not use a real application's data). On macOS, run as the normal logged-in user:

```sh
cp -R xtask/integration/fixture apps/deploy-fixture
cargo generate-lockfile
cargo fmt --all
just build deploy-fixture
just validate deploy-fixture
just deploy deploy-fixture
```

On Linux the same commands work after installing the updated systemd template. Wait for `.xtask/deploy-deploy-fixture.json` to report `succeeded` and inspect the app service. For a self-replacement drill, edit the fixture's `REPORT_READY` constant to `false`, then build and validate again. Instead of calling deploy from the terminal, create the test trigger:

```sh
just build deploy-fixture
just validate deploy-fixture
touch apps/deploy-fixture/data/request-deploy
```

The already-live fixture invokes `just deploy deploy-fixture` itself. The independent job must outlive the invoking process, reject the new startup after the readiness timeout and restore the old fixture. Inspect the failed deployment status and confirm that the old service is running. The fixture intentionally separates its isolated smoke-test acknowledgement from its production readiness failure to exercise the recovery path; never copy this simplified validation into a real app.

Stop the fixture before removing its source or generated runtime files. On macOS first ensure no deployment is queued/running, then unload the application and any idle one-shot worker:

```sh
launchctl bootout "gui/$(id -u)/com.moox.app.deploy-fixture"
launchctl bootout "gui/$(id -u)/com.moox.deploy.deploy-fixture"
```

On Linux, use `systemctl --user stop moox-app@deploy-fixture.service`. An already-unloaded transient job can be absent. Do not remove any live or rollback directories if a deployment is still in progress. After removing the fixture from the workspace, regenerate the normal lockfile.

#### Source and platform checks

The source includes unit tests for target matching, the watch-path filter, candidate fingerprint changes, rejection of unvalidated candidates, successful/first-time promotion and restoration after failed readiness (mock service), stale and mismatched readiness PID rejection, plus macOS-specific tests for launchctl output parsing, XML escaping and native plutil validation of the generated LaunchAgent. In the actual monorepo, run:

```sh
cargo fmt --all
cargo check --locked -p xtask
cargo test --locked -p xtask
cargo clippy --locked -p xtask --all-targets -- -D warnings
just build moox
just build datio-worker
just dev datio-worker
# On disposable macOS and Linux integration environments, after implementing the app contracts:
just build moox
just validate moox
just deploy moox
```

Check that the Datio Worker manifest contains only its expected modules, that an intentionally broken Rust edit does not stop the running dev process, and that Ctrl-C also stops the selected frontend dev processes. Test these behaviors on each supported OS. For macOS and Linux deployments, verify that fresh installation succeeds, an intentional smoke-test failure blocks deployment, a changed candidate is rejected, missing or incorrect readiness PID restores the old live release, and self-replacement continues after the invoking service terminates. Run two successful deployments to verify the one-shot macOS agent is reaped before resubmission. Verify that moox AI can invoke cargo/pnpm/just from the live service environment. Do not test these failure paths against real production data. The pnpm directory-filter syntax was smoke-tested with pnpm 11.25.0 in a three-package fixture (only the selected package and its dependency built). TOML and JSON files were parsed successfully. The extended Rust source, tests and native deployment lifecycles have not been compiled or exercised in a real moox workspace. This environment still has no Rust toolchain, no macOS launchctl environment, and no actual application code. systemd-analyze could not initialize its verification environment in the previous revision. Test on disposable macOS and Linux setups before using the mechanism for live applications. Windows self-deployment is deliberately absent rather than claiming untested Windows service support.
