use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use futures_util::StreamExt;
use laravel::http::client;
use laravel::time::{ToSpan, civil::Date};
use laravel::{Error, Result};
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::sync::Semaphore;

pub(crate) const PAGE_SIZE: usize = 1_000;
const MAX_PACKUMENT_BYTES: usize = 128 * 1024 * 1024;

#[derive(Deserialize)]
pub(crate) struct ChangePage {
    pub(crate) results: Vec<Change>,
    pub(crate) last_seq: i64,
}

#[derive(Deserialize)]
pub(crate) struct Change {
    #[serde(rename(deserialize = "id"))]
    pub(crate) name: String,
    #[serde(rename(deserialize = "seq"))]
    pub(crate) sequence: i64,
    #[serde(default)]
    pub(crate) deleted: bool,
    #[serde(flatten)]
    pub(crate) extra: Map<String, Value>,
}

#[derive(Deserialize)]
pub(crate) struct Packument {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) versions: BTreeMap<String, Value>,
    #[serde(default)]
    pub(crate) time: BTreeMap<String, Value>,
    /// Every other top-level field (description, dist-tags, maintainers, readme, repository, ...).
    #[serde(flatten)]
    pub(crate) rest: Map<String, Value>,
}

impl Packument {
    pub(crate) fn unpublished(&self) -> bool {
        self.versions.is_empty() && self.time.contains_key("unpublished")
    }
}

#[derive(Clone, Deserialize)]
pub(crate) struct Downloads {
    pub(crate) downloads: i64,
    pub(crate) start: Date,
    pub(crate) end: Date,
    pub(crate) package: String,
    #[serde(flatten)]
    pub(crate) extra: Map<String, Value>,
}

pub(crate) struct Registry {
    client: client::Client,
    slots: Semaphore,
}

impl Registry {
    pub(crate) fn new() -> Self {
        let agent = laravel::config().section::<crate::Settings>().agent.clone();
        Self {
            client: client::Client::new()
                .configure_transport(|transport| {
                    transport
                        .redirect(reqwest::redirect::Policy::none())
                        .gzip(true)
                })
                .user_agent(&agent)
                .timeout(15.seconds()),
            slots: Semaphore::new(8),
        }
    }

    pub(crate) async fn changes(&mut self, sequence: i64) -> Result<ChangePage> {
        let _permit = self.slot().await?;
        Ok(self
            .client
            .get("https://replicate.npmjs.com/_changes")
            .query([("since", sequence), ("limit", PAGE_SIZE as i64)])
            .await?
            .ensure_successful()?
            .json()?)
    }

    pub(crate) async fn package(&mut self, name: &str) -> Result<Option<Packument>> {
        let _permit = self.slot().await?;
        let response = self
            .client
            .get(format!("https://registry.npmjs.org/{}", encoded_name(name)))
            .stream()
            .await?;
        if matches!(response.status().as_u16(), 404 | 410) {
            return Ok(None);
        }
        if response.status().as_u16() == 429 || response.status().is_server_error() {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        if !response.successful() {
            return Err(Error::msg(format!(
                "npm metadata for {name} returned HTTP {}",
                response.status()
            )));
        }
        let mut chunks = response.chunks();
        let mut body = Vec::new();
        while let Some(chunk) = chunks.next().await {
            let chunk = chunk?;
            if body.len() + chunk.len() > MAX_PACKUMENT_BYTES {
                return Err(Error::msg(format!(
                    "npm metadata for {name} exceeds the 128 MiB import limit"
                )));
            }
            body.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&body)
            .map(Some)
            .map_err(|error| Error::msg(format!("Invalid npm metadata for {name}: {error}")))
    }

    pub(crate) async fn downloads(&mut self, name: &str) -> Result<Option<Downloads>> {
        let _permit = self.slot().await?;
        let response = self
            .client
            .get(format!(
                "https://api.npmjs.org/downloads/point/last-week/{}",
                encoded_name(name)
            ))
            .await?;
        if matches!(response.status().as_u16(), 404 | 410) {
            return Ok(None);
        }
        let mut response = response;
        for _ in 0..4 {
            if response.status().as_u16() != 429 && !response.status().is_server_error() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            response = self
                .client
                .get(format!(
                    "https://api.npmjs.org/downloads/point/last-week/{}",
                    encoded_name(name)
                ))
                .await?;
            if matches!(response.status().as_u16(), 404 | 410) {
                return Ok(None);
            }
        }
        Ok(Some(response.ensure_successful()?.json()?))
    }

    pub(crate) async fn downloads_bulk(
        &mut self,
        names: &[&str],
    ) -> Result<HashMap<String, Downloads>> {
        let _permit = self.slot().await?;
        let joined = names.join(",");
        let mut response = self
            .client
            .get(format!(
                "https://api.npmjs.org/downloads/point/last-week/{joined}"
            ))
            .await?;
        for _ in 0..4 {
            if response.status().as_u16() != 429 && !response.status().is_server_error() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            response = self
                .client
                .get(format!(
                    "https://api.npmjs.org/downloads/point/last-week/{joined}"
                ))
                .await?;
        }
        let value: Value = response.ensure_successful()?.json()?;
        let mut downloads = HashMap::new();
        if names.len() == 1 {
            let row: Downloads = serde_json::from_value(value)
                .map_err(|error| Error::msg(format!("Invalid npm download statistics: {error}")))?;
            downloads.insert(row.package.clone(), row);
            return Ok(downloads);
        }
        let object = value
            .as_object()
            .ok_or_else(|| Error::msg("Invalid npm bulk download statistics"))?;
        for (name, row) in object {
            if row.is_null() {
                continue;
            }
            downloads.insert(
                name.clone(),
                serde_json::from_value(row.clone()).map_err(|error| {
                    Error::msg(format!("Invalid npm download statistics: {error}"))
                })?,
            );
        }
        Ok(downloads)
    }

    pub(crate) async fn advisories(&mut self) -> Result<Vec<u8>> {
        let _permit = self.slot().await?;
        Ok(self
            .client
            .get("https://osv-vulnerabilities.storage.googleapis.com/npm/all.zip")
            .await?
            .ensure_successful()?
            .bytes()
            .to_vec())
    }

    async fn slot(&self) -> Result<tokio::sync::SemaphorePermit<'_>> {
        self.slots
            .acquire()
            .await
            .map_err(|_| Error::msg("npm request limiter closed"))
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    fn valid_segment(segment: &str) -> bool {
        !segment.is_empty()
            && !matches!(segment, "." | "..")
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte))
    }
    if let Some(scoped) = name.strip_prefix('@') {
        return scoped
            .split_once('/')
            .is_some_and(|(scope, name)| valid_segment(scope) && valid_segment(name));
    }
    valid_segment(name)
}

fn encoded_name(name: &str) -> String {
    name.replace('@', "%40").replace('/', "%2F")
}
