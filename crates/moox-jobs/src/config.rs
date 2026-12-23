use laravel::config::Section;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Density {
    Individual = 1,
    Balanced,
    Throughput,
}

impl TryFrom<u8> for Density {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Individual),
            2 => Ok(Self::Balanced),
            3 => Ok(Self::Throughput),
            _ => Err("MOOX_JOBS_DENSITY must be 1, 2 or 3"),
        }
    }
}

impl From<Density> for u8 {
    fn from(value: Density) -> Self {
        value as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub verbosity: u8,
    pub density: Density,
    pub capabilities: Capabilities,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub flow: bool,
    pub history: bool,
    pub failure_groups: bool,
    pub individual_runs: bool,
    pub percentiles: bool,
    pub classes: bool,
    pub diagnostics: bool,
}

#[derive(Debug, Clone, Section)]
pub struct Settings {
    #[env("MOOX_JOBS_VERBOSITY", default = 3)]
    pub verbosity: u8,
    #[env("MOOX_JOBS_DENSITY", default = 2)]
    pub density: u8,
    #[env("MOOX_JOBS_QUEUES", separator = ",")]
    pub queues: Vec<String>,
    #[env("MOOX_JOBS_CONCURRENCY", default = 1)]
    pub concurrency: u16,
    #[env("MOOX_JOBS_KEEP_HOURS", default = 24)]
    pub keep_hours: u32,
    #[env("MOOX_JOBS_TICK_ENABLED", default = false)]
    pub tick_enabled: bool,
    #[env("MOOX_JOBS_TICK_TOKEN", default = "")]
    pub tick_token: String,
}

pub fn profile(verbosity: u8, density: u8) -> laravel::Result<Profile> {
    if !(1..=3).contains(&verbosity) {
        return Err(laravel::Error::msg("verbosity must be 1, 2 or 3"));
    }
    let standard = verbosity >= 2;
    let detailed = verbosity == 3;
    Ok(Profile {
        verbosity,
        density: density.try_into().map_err(laravel::Error::msg)?,
        capabilities: Capabilities {
            flow: standard,
            history: standard,
            failure_groups: standard,
            individual_runs: detailed,
            percentiles: detailed,
            classes: detailed,
            diagnostics: detailed,
        },
    })
}

impl Settings {
    pub fn profile(&self) -> laravel::Result<Profile> {
        profile(self.verbosity, self.density)
    }

    pub fn validate(&self) -> laravel::Result<()> {
        self.profile()?;
        if self.concurrency == 0 {
            return Err(laravel::Error::msg(
                "MOOX_JOBS_CONCURRENCY must be at least 1",
            ));
        }
        if self.keep_hours == 0 {
            return Err(laravel::Error::msg(
                "MOOX_JOBS_KEEP_HOURS must be at least 1",
            ));
        }
        if self.tick_enabled && self.tick_token.is_empty() {
            return Err(laravel::Error::msg(
                "MOOX_JOBS_TICK_TOKEN is required when MOOX_JOBS_TICK_ENABLED is true",
            ));
        }
        Ok(())
    }

    pub fn queues(&self) -> Vec<String> {
        let queues: Vec<String> = self
            .queues
            .iter()
            .map(|queue| queue.trim().to_owned())
            .filter(|queue| !queue.is_empty())
            .collect();
        if queues.is_empty() {
            vec![default_queue()]
        } else {
            queues
        }
    }
}

pub fn default_queue() -> String {
    let manager = laravel::queue::manager();
    let connection = manager.default_connection();
    laravel::config()
        .queue
        .connections
        .get(connection)
        .map(|config| config.queue().to_owned())
        .unwrap_or_else(|| "default".to_owned())
}

pub fn settings() -> Settings {
    laravel::config().section::<Settings>().clone()
}
