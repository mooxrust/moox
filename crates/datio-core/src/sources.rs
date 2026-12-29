use std::{future::Future, pin::Pin};

pub use datio_sync::{Mode, Phase};
use laravel::{Error, Result, config::Config, time::Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Role, register_role};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Endpoint {
    pub kind: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Access {
    pub endpoints: Vec<Endpoint>,
    pub authentication: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct License {
    pub scope: String,
    pub identifier: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RateLimit {
    pub key: String,
    pub requests: Option<u32>,
    pub period_seconds: Option<u32>,
    pub concurrency: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceDefinition {
    pub id: String,
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub homepage_url: Option<String>,
    pub operator: Option<String>,
    pub implementation: String,
    pub definition_version: u32,
    pub revision: u32,
    pub access: Access,
    pub licenses: Vec<License>,
    pub rate_limits: Vec<RateLimit>,
    pub configuration: Value,
}

impl SourceDefinition {
    pub fn new(id: &str, key: &str, name: &str, homepage: &str, operator: &str) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            name: name.into(),
            description: None,
            homepage_url: Some(homepage.into()),
            operator: Some(operator.into()),
            implementation: key.into(),
            definition_version: 1,
            revision: 1,
            access: Access::default(),
            licenses: vec![],
            rate_limits: vec![],
            configuration: serde_json::json!({}),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if !uuid::Uuid::parse_str(&self.id).is_ok_and(|id| !id.is_nil())
            || !valid_key(&self.key)
            || self.name.trim().is_empty()
            || self.implementation.trim().is_empty()
            || self.definition_version != 1
            || self.revision == 0
            || !self.configuration.is_object()
            || contains_credentials(&self.configuration)
            || self.revision > i32::MAX as u32
            || self.rate_limits.iter().any(|limit| {
                !valid_key(&limit.key)
                    || limit.requests == Some(0)
                    || limit.period_seconds == Some(0)
                    || limit.concurrency == Some(0)
                    || limit.requests.is_some() != limit.period_seconds.is_some()
                    || (limit.requests.is_none() && limit.concurrency.is_none())
            })
        {
            return Err(Error::msg("Invalid Datio source definition"));
        }
        Ok(())
    }
}

fn contains_credentials(value: &Value) -> bool {
    match value {
        Value::Object(object) => object.iter().any(|(key, value)| {
            matches!(
                key.to_ascii_lowercase().as_str(),
                "password"
                    | "token"
                    | "api_key"
                    | "secret"
                    | "authorization"
                    | "access_token"
                    | "private_key"
            ) || contains_credentials(value)
        }),
        Value::Array(values) => values.iter().any(contains_credentials),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    Ok,
    Degraded,
    Failed,
    Unknown,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Records,
    Days,
    Bytes,
    Seconds,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Accuracy {
    Exact,
    Estimated,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProgressState {
    Pending,
    Running,
    Paused,
    Completed,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metric {
    pub key: String,
    pub value: Option<i64>,
    pub unit: Unit,
    pub accuracy: Accuracy,
    pub observed_at: Option<Timestamp>,
}

impl Metric {
    pub fn records(key: &str, value: Option<i64>) -> Self {
        Self {
            key: key.into(),
            value,
            unit: Unit::Records,
            accuracy: Accuracy::Exact,
            observed_at: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progress {
    pub key: String,
    pub mode: Mode,
    pub state: ProgressState,
    pub unit: Unit,
    pub run_key: Option<String>,
    pub completed_units: Option<i64>,
    pub total_units: Option<i64>,
    pub percent: Option<f64>,
    pub rate_per_second: Option<f64>,
    pub eta_seconds: Option<i64>,
    pub observed_at: Option<Timestamp>,
}

impl Progress {
    pub fn new(
        key: &str,
        mode: Mode,
        state: ProgressState,
        unit: Unit,
        completed: Option<i64>,
        total: Option<i64>,
    ) -> Self {
        Self {
            key: key.into(),
            mode,
            state,
            unit,
            run_key: None,
            completed_units: completed,
            total_units: total,
            percent: None,
            rate_per_second: None,
            eta_seconds: None,
            observed_at: None,
        }
    }

    pub(crate) fn calculate(&mut self, previous: Option<&Self>, at: Timestamp) {
        self.percent = match (self.completed_units, self.total_units) {
            (Some(done), Some(total)) if total > 0 => {
                Some((100.0 * done as f64 / total as f64).clamp(0.0, 100.0))
            }
            (Some(0), Some(0)) if self.state == ProgressState::Completed => Some(100.0),
            _ => None,
        };
        self.rate_per_second = None;
        self.eta_seconds = None;
        if self.state == ProgressState::Completed {
            self.eta_seconds = Some(0);
        } else if self.state == ProgressState::Running
            && let Some(previous) = previous
            && previous.unit == self.unit
            && previous.run_key == self.run_key
            && previous.mode == self.mode
            && previous.state == ProgressState::Running
            && let (Some(done), Some(before), Some(time)) = (
                self.completed_units,
                previous.completed_units,
                previous.observed_at,
            )
        {
            let elapsed = at.as_second() - time.as_second();
            if done > before && elapsed > 0 {
                let rate = (done - before) as f64 / elapsed as f64;
                self.rate_per_second = Some(rate);
                if let Some(total) = self.total_units
                    && total >= done
                {
                    let eta = ((total - done) as f64 / rate).ceil();
                    if eta.is_finite() && eta < i64::MAX as f64 {
                        self.eta_seconds = Some(eta as i64);
                    }
                }
            }
        }
        self.observed_at = Some(at);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub mode: Mode,
    pub phase: Option<Phase>,
    pub health: Health,
    pub last_success_at: Option<Timestamp>,
    pub last_error_at: Option<Timestamp>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub metrics: Vec<Metric>,
    pub progress: Vec<Progress>,
}

impl Observation {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            phase: None,
            health: Health::Ok,
            last_success_at: None,
            last_error_at: None,
            error_code: None,
            error_message: None,
            metrics: vec![],
            progress: vec![],
        }
    }

    pub fn validate(&self) -> Result<()> {
        let mut keys = std::collections::BTreeSet::new();
        for metric in &self.metrics {
            if !valid_key(&metric.key)
                || !keys.insert(&metric.key)
                || metric.value.is_some_and(|value| value < 0)
            {
                return Err(Error::msg("Invalid or duplicate Datio metric"));
            }
        }
        keys.clear();
        for progress in &self.progress {
            if !valid_key(&progress.key)
                || !keys.insert(&progress.key)
                || progress.completed_units.is_some_and(|value| value < 0)
                || progress.total_units.is_some_and(|value| value < 0)
                || matches!((progress.completed_units, progress.total_units), (Some(done), Some(total)) if done > total)
                || (progress.state == ProgressState::Completed
                    && matches!((progress.completed_units, progress.total_units), (Some(done), Some(total)) if done != total))
            {
                return Err(Error::msg("Invalid or duplicate Datio progress"));
            }
        }
        Ok(())
    }

    pub fn continuous(&mut self, mode: Mode) {
        self.progress.push(Progress::new(
            mode.label(),
            mode,
            if self.mode == mode {
                ProgressState::Running
            } else {
                ProgressState::Pending
            },
            Unit::Records,
            None,
            None,
        ));
    }

    /// Health follows repeated failures, not single ones. A source that runs
    /// hundreds of jobs a minute drops one to a lagging mirror or a truncated
    /// response without being impaired, so it takes a second recent failure,
    /// with nothing successful since, before the source counts as degraded.
    /// Every failure stays visible as history in `last_error_at` either way.
    pub async fn observe_queue(&mut self, queue: &str) -> Result<()> {
        const WINDOW_SECONDS: i64 = 900;
        const FAILURES_UNTIL_DEGRADED: i64 = 2;

        let failures = laravel::db::query!(
            "SELECT failed_at AT TIME ZONE 'UTC' FROM failed_jobs
             WHERE queue={queue} ORDER BY failed_at DESC LIMIT {FAILURES_UNTIL_DEGRADED}"
        )
        .select_as::<Timestamp>()
        .await?;
        self.last_error_at = failures.first().copied();
        let now = laravel::now().timestamp().as_second();
        if let Some(at) = self.last_error_at
            && failures.len() as i64 >= FAILURES_UNTIL_DEGRADED
            && failures
                .iter()
                .all(|failure| now - failure.as_second() < WINDOW_SECONDS)
            && self
                .last_success_at
                .is_none_or(|success| success.as_second() <= at.as_second())
        {
            self.error_code = Some("job_failed".into());
            self.error_message = Some("Source jobs keep failing; inspect Jobs for details".into());
            self.health = Health::Degraded;
        }
        Ok(())
    }
}

pub type Collection = Pin<Box<dyn Future<Output = Result<Observation>> + Send>>;

/// What Datio Core needs to calculate the hourly statistics of a source: where its tables are,
/// and how `records_total` of the source is called on the dashboard.
#[derive(Clone, Copy, Debug)]
pub struct Statistics {
    pub(crate) schema: &'static str,
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
}

impl Statistics {
    /// A registry, whose main records are packages under any name, such as crates or modules.
    pub const fn packages(schema: &'static str, label: &'static str) -> Self {
        Self {
            schema,
            key: "packages_total",
            label,
        }
    }

    /// A source of code repositories. They are not added to the packages of the registries.
    pub const fn repositories(schema: &'static str) -> Self {
        Self {
            schema,
            key: "repositories_total",
            label: "Repositories",
        }
    }
}

#[derive(Clone)]
pub struct SourceDriver {
    pub definition: SourceDefinition,
    pub statistics: Statistics,
    pub enabled: fn() -> bool,
    pub collect: fn() -> Collection,
}

#[derive(Clone, Default)]
pub(crate) struct Registry(pub Vec<SourceDriver>);

pub fn register_source(config: &mut Config, driver: SourceDriver) {
    if config.get::<Registry>().is_none() {
        config.set(Registry::default());
    }
    config.section_mut::<Registry>().0.push(driver);
    register_role(config, Role::Worker);
}

pub(crate) fn drivers() -> Vec<SourceDriver> {
    laravel::config()
        .get::<Registry>()
        .cloned()
        .unwrap_or_default()
        .0
}

pub(crate) fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 100
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
}
