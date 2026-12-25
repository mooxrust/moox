use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::time::Duration;

use futures_util::StreamExt;
use laravel::http::client;
use laravel::time::{ToSpan, civil::Date};
use laravel::{Error, Result};
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::io::AsyncWriteExt;
use tokio::sync::Semaphore;

pub(crate) const PAGE_SIZE: usize = 1_000;
const MAX_PACKUMENT_BYTES: usize = 128 * 1024 * 1024;
/// npm's download period for the last completed day.
const PREVIOUS_DAY: &str = "last-day";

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

/// What npm answered. The three cases are decided once, here, instead of
/// leaving each caller to read status codes: statistics, none for this request,
/// or a rate limit that means "come back later".
pub(crate) enum Reply<T> {
    Data(T),
    Missing,
    Limited,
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
        let config = laravel::config();
        let settings = config.section::<crate::Settings>();
        let agent = settings.agent.clone();
        Self {
            client: client::Client::new()
                .configure_transport(|transport| {
                    transport
                        .redirect(reqwest::redirect::Policy::none())
                        .gzip(true)
                })
                .user_agent(&agent)
                .timeout(15.seconds()),
            slots: Semaphore::new(settings.concurrency.max(1) as usize),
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

    /// Asks for `last-day`, which npm fills with the previous day once it has
    /// rolled over UTC midnight. 429 and server errors are retried a few times;
    /// 404 and 410 mean npm has no statistics for the requested packages.
    /// Failing on those would abort the whole batch and leave every package in
    /// it unchecked, so the same batch would be retried forever.
    async fn point(&self, packages: &str) -> Result<Reply<client::Response>> {
        let url = format!("https://api.npmjs.org/downloads/point/{PREVIOUS_DAY}/{packages}");
        let mut response = self.client.get(url.as_str()).await?;
        for _ in 0..4 {
            if response.status().as_u16() != 429 && !response.status().is_server_error() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            response = self.client.get(url.as_str()).await?;
        }
        if matches!(response.status().as_u16(), 404 | 410) {
            return Ok(Reply::Missing);
        }
        if response.status().as_u16() == 429 {
            return Ok(Reply::Limited);
        }
        Ok(Reply::Data(response))
    }

    pub(crate) async fn downloads(&mut self, name: &str) -> Result<Reply<Downloads>> {
        let _permit = self.slot().await?;
        let response = match self.point(&encoded_name(name)).await? {
            Reply::Data(response) => response,
            Reply::Missing => return Ok(Reply::Missing),
            Reply::Limited => return Ok(Reply::Limited),
        };
        Ok(Reply::Data(response.ensure_successful()?.json()?))
    }

    pub(crate) async fn downloads_bulk(
        &mut self,
        names: &[&str],
    ) -> Result<Reply<HashMap<String, Downloads>>> {
        let _permit = self.slot().await?;
        let response = match self.point(&names.join(",")).await? {
            Reply::Data(response) => response,
            Reply::Missing => return Ok(Reply::Missing),
            Reply::Limited => return Ok(Reply::Limited),
        };
        let value: Value = response.ensure_successful()?.json()?;
        let mut downloads = HashMap::new();
        if names.len() == 1 {
            let row: Downloads = serde_json::from_value(value)
                .map_err(|error| Error::msg(format!("Invalid npm download statistics: {error}")))?;
            downloads.insert(row.package.clone(), row);
            return Ok(Reply::Data(downloads));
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
        Ok(Reply::Data(downloads))
    }

    pub(crate) async fn advisories(&mut self, path: PathBuf) -> Result<()> {
        let _permit = self.slot().await?;
        let response = self
            .client
            .get("https://osv-vulnerabilities.storage.googleapis.com/npm/all.zip")
            .timeout(2.minutes())
            .stream()
            .await?;
        if response.status().as_u16() != 200 {
            return Err(Error::msg(format!(
                "npm OSV download returned {}",
                response.status()
            )));
        }
        let dir = path
            .parent()
            .ok_or_else(|| Error::msg("Missing OSV directory"))?;
        tokio::fs::create_dir_all(dir).await?;
        let temp = tempfile::NamedTempFile::new_in(dir)?;
        let mut file = tokio::fs::File::from_std(temp.reopen()?);
        let mut chunks = response.chunks();
        while let Some(chunk) = chunks.next().await {
            file.write_all(&chunk?).await?;
        }
        file.flush().await?;
        file.sync_all().await?;
        drop(file);
        let checked = tokio::task::spawn_blocking(move || -> Result<_> {
            let mut archive = zip::ZipArchive::new(temp.reopen()?).map_err(std::io::Error::from)?;
            let mut has_json = false;
            for index in 0..archive.len() {
                let mut entry = archive.by_index(index).map_err(std::io::Error::from)?;
                has_json |= entry.name().ends_with(".json") && entry.size() > 0;
                // Reading to EOF verifies each entry's CRC without extracting paths.
                std::io::copy(&mut entry, &mut std::io::sink())?;
            }
            if !has_json {
                return Err(Error::msg("No advisories in npm OSV archive"));
            }
            Ok(temp)
        })
        .await
        .map_err(|error| Error::msg(error.to_string()))??;
        checked.persist(path).map_err(|error| error.error)?;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::Packument;

    #[test]
    fn unpublished_packument_without_versions_parses() {
        let raw = br##"{"_id":"discord-information","_rev":"2-f324c55fda65f4a0f77400f2eac013f8","name":"discord-information","time":{"created":"2022-06-03T19:52:25.796Z","1.0.0":"2022-06-03T19:52:26.117Z","modified":"2022-06-05T15:03:54.571Z","unpublished":{"time":"2022-06-03T21:58:02.701Z","versions":["1.0.0"]}},"maintainers":[{"email":"a@b.c","name":"skyler-ab"}]}"##;
        let packument: Packument = serde_json::from_slice(raw).expect("must parse");
        assert!(packument.versions.is_empty());
        assert!(packument.unpublished());
    }
}
