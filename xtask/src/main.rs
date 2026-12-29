#![forbid(unsafe_code)]

mod build;
mod clean;
mod components;
mod components_diff;
mod deps;
mod design;
mod dev;
mod generate;
mod openapi;
mod run;
mod targets;
mod work;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::{
    fs::{self, File, OpenOptions},
    path::Path,
};

#[derive(Parser)]
#[command(name = "xtask", about = "moox build and development tooling")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate missing apps from blueprints and refresh overlays.
    Generate {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Recreate generated apps from the current Laravel Rust skeleton.
    Rebuild {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Build all apps, a suite or an individual app.
    Build {
        #[arg(default_value = "all")]
        target: String,
    },
    /// Develop selected apps, watching source files.
    Dev {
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
    /// Mirror the Paraframe boards in design/boards.toml into design/ and show them.
    DesignPull { board: Option<String> },
    /// Write STATUS.md, the index of work/.
    Status,
    /// Validate work/ and check that STATUS.md is up to date.
    WorkCheck,
    /// Check changed paths against the working branch declarations.
    Scope,
    /// Check pinned main dependencies and report newer releases.
    Deps,
    /// Compare committed OpenAPI specifications with the version on the base branch.
    OpenapiCheck,
    /// Report packages that build their own central UI component.
    ComponentsCheck,
    /// Compare admin and web component previews and check regression baselines.
    ComponentsDiff {
        #[arg(long)]
        update: bool,
    },
    /// Create an open issue, sign the commit and publish it on the current branch.
    IssueCreate(work::write::Create),
    /// Claim a ready issue, publish the signed commit and recheck other branches.
    IssueClaim(work::write::Claim),
    /// Remove finished issues that nothing refers to.
    IssuePrune(work::prune::Prune),
    /// Remove a worker's clean worktrees whose pull request is merged.
    WorktreePrune(work::worktree::Prune),
    /// List open issues and changes on locally available branches.
    Issues { scope: Option<String> },
    /// List relevant issues with their parents and blockers.
    Context { scope: String },
}

fn lock_workspace(root: &Path) -> Result<File> {
    let dir = root.join(".xtask");
    fs::create_dir_all(&dir)?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("workspace.lock"))?;
    lock.try_lock()
        .map_err(|error| anyhow::anyhow!("Cannot lock xtask workspace: {error}"))?;
    Ok(lock)
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Generate { target } => generate::execute(&target, false),
        Command::Rebuild { target } => generate::execute(&target, true),
        Command::Build { target } => {
            generate::ensure(&target)?;
            build::execute(&target)
        }
        Command::Dev { target } => {
            generate::ensure(&target)?;
            dev::execute(&target)
        }
        Command::Run { target } => {
            generate::ensure(&target)?;
            run::execute(&target)
        }
        Command::Clean => {
            let _lock = lock_workspace(&targets::root()?)?;
            clean::artifacts()
        }
        Command::CleanCache => clean::cache(),
        Command::CleanAll => {
            let _lock = lock_workspace(&targets::root()?)?;
            clean::all()
        }
        Command::IssueCreate(args) => work::write::run(work::write::Action::Create(args)),
        Command::IssueClaim(args) => work::write::run(work::write::Action::Claim(args)),
        Command::IssuePrune(args) => work::prune::run(args),
        Command::WorktreePrune(args) => work::worktree::prune(args),
        Command::DesignPull { board } => design::pull(board.as_deref().filter(|b| !b.is_empty())),
        Command::Status => work::write_index(),
        Command::WorkCheck => work::check(),
        Command::Scope => work::scope::check(),
        Command::Deps => deps::check(),
        Command::OpenapiCheck => openapi::check(),
        Command::ComponentsCheck => components::check(),
        Command::ComponentsDiff { update } => components_diff::run(update),
        Command::Issues { scope } => {
            work::overview::show(scope.as_deref().filter(|s| !s.is_empty()), false)
        }
        Command::Context { scope } => work::overview::show(Some(&scope), true),
    }
}
