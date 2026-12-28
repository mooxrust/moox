use laravel::http::client;
use laravel::time::ToSpan;
use laravel::{Error, Result};
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::sync::Semaphore;

pub(crate) const PAGE_SIZE: usize = 2_000;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct IndexEntry {
    pub(crate) path: String,
    pub(crate) version: String,
    pub(crate) timestamp: String,
    /// Every field the index adds later.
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
                    transport.redirect(reqwest::redirect::Policy::none())
                })
                .user_agent(&agent)
                .timeout(15.seconds()),
            slots: Semaphore::new(settings.concurrency.max(1) as usize),
        }
    }

    pub(crate) async fn index(&mut self, since: Option<&str>) -> Result<Vec<IndexEntry>> {
        let _permit = self.slot().await?;
        let request = self
            .client
            .get("https://index.golang.org/index")
            .query([("limit", PAGE_SIZE.to_string())]);
        let response = match since {
            Some(since) => request.query([("since", since)]).await?,
            None => request.await?,
        }
        .ensure_successful()?;
        let text = std::str::from_utf8(response.bytes())
            .map_err(|error| Error::msg(format!("Invalid Go index encoding: {error}")))?;
        text.lines()
            .map(|line| {
                serde_json::from_str(line)
                    .map_err(|error| Error::msg(format!("Invalid Go index entry: {error}")))
            })
            .collect()
    }

    pub(crate) async fn manifest(&mut self, path: &str, version: &str) -> Result<Option<String>> {
        let Some(path) = escape_module_path(path) else {
            return Ok(None);
        };
        let Some(version) = escape_proxy_segment(version) else {
            return Ok(None);
        };
        let _permit = self.slot().await?;
        let response = self
            .fetch(&format!(
                "https://proxy.golang.org/cached-only/{path}/@v/{version}.mod"
            ))
            .await?;
        // 403 means the proxy withholds this module (blocklist, invalid path or
        // a version it refuses to serve); like 404/410 it is permanently absent,
        // not a transient failure to retry.
        if matches!(response.status().as_u16(), 403 | 404 | 410) {
            return Ok(None);
        }
        let response = response.ensure_successful()?;
        Ok(Some(response.text().into_owned()))
    }

    /// The proxy's `.info` document: version, time and the VCS origin (URL, ref, hash, subdir).
    pub(crate) async fn info(&mut self, path: &str, version: &str) -> Result<Option<Value>> {
        let (Some(path), Some(version)) = (escape_module_path(path), escape_proxy_segment(version))
        else {
            return Ok(None);
        };
        let _permit = self.slot().await?;
        let response = self
            .fetch(&format!(
                "https://proxy.golang.org/cached-only/{path}/@v/{version}.info"
            ))
            .await?;
        if matches!(response.status().as_u16(), 403 | 404 | 410) {
            return Ok(None);
        }
        Ok(Some(response.ensure_successful()?.json()?))
    }

    pub(crate) async fn vulnerabilities(&mut self) -> Result<Value> {
        let _permit = self.slot().await?;
        Ok(self
            .client
            .get("https://vuln.go.dev/index/modules.json")
            .await?
            .ensure_successful()?
            .json()?)
    }

    /// Rate limits and server errors are transient, unlike the 403, 404 and 410
    /// that mean the proxy has no manifest for a version, so they are retried
    /// here instead of failing the surrounding batch.
    async fn fetch(&self, url: &str) -> Result<client::Response> {
        let mut response = self.client.get(url).await?;
        for _ in 0..4 {
            if response.status().as_u16() != 429 && !response.status().is_server_error() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            response = self.client.get(url).await?;
        }
        Ok(response)
    }

    async fn slot(&self) -> Result<tokio::sync::SemaphorePermit<'_>> {
        self.slots
            .acquire()
            .await
            .map_err(|_| Error::msg("Go request limiter closed"))
    }
}

fn escape_module_path(path: &str) -> Option<String> {
    path.split('/')
        .map(escape_proxy_segment)
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
}

fn escape_proxy_segment(segment: &str) -> Option<String> {
    if segment.is_empty()
        || matches!(segment, "." | "..")
        || !segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.~+".contains(&byte))
    {
        return None;
    }
    let mut escaped = String::new();
    for character in segment.chars() {
        if character.is_ascii_uppercase() {
            escaped.push('!');
            escaped.push(character.to_ascii_lowercase());
        } else {
            escaped.push(character);
        }
    }
    Some(escaped)
}
