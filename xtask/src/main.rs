#![forbid(unsafe_code)]

mod build;
mod clean;
mod deploy;
mod dev;
mod generate;
mod release;
mod run;
mod targets;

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
        Command::Generate { target } => generate::execute(&target, false),
        Command::Rebuild { target } => generate::execute(&target, true),
        Command::Build { target } => {
            generate::ensure(&target)?;
            build::execute(&target)
        }
        Command::Validate { target } => {
            generate::ensure(&target)?;
            release::validate(&target)
        }
        Command::Deploy { target } => deploy::execute(&target),
        Command::Promote { app, fingerprint } => deploy::promote(&app, &fingerprint),
        Command::Dev { target } => {
            generate::ensure(&target)?;
            dev::execute(&target)
        }
        Command::Run { target } => {
            generate::ensure(&target)?;
            run::execute(&target)
        }
        Command::Clean => {
            let _lock = release::lock(&targets::root()?, false)?;
            clean::artifacts()
        }
        Command::CleanCache => clean::cache(),
        Command::CleanAll => {
            let _lock = release::lock(&targets::root()?, false)?;
            clean::all()
        }
    }
}
