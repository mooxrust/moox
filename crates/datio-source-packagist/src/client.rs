use crate::Settings;
use laravel::{Error, Result, http::client, prelude::*};
use serde_json::Value;
use tokio::sync::Semaphore;
use url::Url;

const API_CONCURRENCY: usize = 10;
const STATIC_CONCURRENCY: usize = 20;

pub struct Packagist {
    settings: Settings,
    http: client::Client,
    api: Semaphore,
    files: Semaphore,
}
pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub modified: Option<String>,
}
fn strip_nul(value: &mut Value) {
    match value {
        Value::String(text) if text.contains('\0') => *text = text.replace('\0', ""),
        Value::Array(rows) => rows.iter_mut().for_each(strip_nul),
        Value::Object(map) => {
            let mut cleaned = serde_json::Map::new();
            for (mut key, mut item) in std::mem::take(map) {
                key.retain(|character| character != '\0');
                strip_nul(&mut item);
                cleaned.insert(key, item);
            }
            *map = cleaned;
        }
        _ => (),
    }
}
pub fn package(name: &str) -> Result<(&str, &str)> {
    name.split_once('/')
        .filter(|(a, b)| {
            [a, b].iter().all(|s| {
                !s.is_empty()
                    && !s.starts_with('.')
                    && s.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            })
        })
        .ok_or_else(|| Error::msg("Invalid Composer package"))
}
pub fn expand(body: &Value, name: &str) -> Result<Vec<Value>> {
    let packages = body["packages"]
        .as_object()
        .ok_or_else(|| Error::msg("Missing metadata"))?;
    // Packagist omits the entry for a package it no longer lists. That means no
    // versions, the same as the empty array it sends in other cases.
    let Some(rows) = packages.get(name) else {
        return Ok(Vec::new());
    };
    let rows = rows
        .as_array()
        .ok_or_else(|| Error::msg("Missing metadata"))?;
    let mut previous = serde_json::Map::new();
    let mut versions = Vec::new();
    for row in rows {
        let fields = row
            .as_object()
            .ok_or_else(|| Error::msg("Invalid metadata"))?;
        match body.get("minified") {
            None => previous = fields.clone(),
            Some(v) if v == "composer/2.0" && versions.is_empty() => previous = fields.clone(),
            Some(v) if v == "composer/2.0" => {
                for (k, v) in fields {
                    if v == "__unset" {
                        previous.remove(k);
                    } else {
                        previous.insert(k.clone(), v.clone());
                    }
                }
            }
            _ => return Err(Error::msg("Unsupported Composer compression")),
        }
        versions.push(Value::Object(previous.clone()));
    }
    Ok(versions)
}
impl Packagist {
    pub fn new(settings: Settings) -> Result<Self> {
        settings.validate()?;
        let http = client::Client::new()
            .configure_transport(|b| b.redirect(reqwest::redirect::Policy::none()))
            .user_agent(&settings.agent)
            .timeout(i64::from(settings.timeout).seconds());
        Ok(Self {
            http,
            settings,
            api: Semaphore::new(API_CONCURRENCY),
            files: Semaphore::new(STATIC_CONCURRENCY),
        })
    }
    async fn send(&self, url: Url, modified: Option<&str>) -> Result<Reply> {
        let s = &self.settings;
        if !s.enabled || !s.contact() {
            return Err(Error::msg(
                "Enable Packagist and configure a real mailto contact first",
            ));
        }
        let semaphore = if url.host_str() == Some("repo.packagist.org") {
            &self.files
        } else {
            &self.api
        };
        let _permit = semaphore
            .acquire()
            .await
            .map_err(|_| Error::msg("Packagist request limiter closed"))?;
        let mut request = self
            .http
            .get(url.as_str())
            .retry(3, 1.seconds())
            .retry_when(|e, _| {
                e.response()
                    .is_none_or(|r| r.status() == 429 || r.status().is_server_error())
            });
        if let Some(date) = modified {
            request = request.header("If-Modified-Since", date);
        }
        if url.host_str() == Some("packagist.org") && !s.key.is_empty() {
            request = request.header("Authorization", format!("Bearer {}:{}", s.username, s.key));
        }
        let result = request.await;
        let response = match &result {
            Ok(r) => r,
            Err(e) => e
                .response()
                .ok_or_else(|| Error::msg("Packagist transport error"))?,
        };
        let status = response.status().as_u16();
        let mut body = match status {
            304 | 404 => Value::Null,
            200 => response
                .json::<Value>()
                .map_err(|_| Error::msg("Invalid Packagist JSON"))?,
            400 if url.path() == "/metadata/changes.json" && url.query().is_none() => response
                .json::<Value>()
                .map_err(|_| Error::msg("Invalid initial cursor"))?,
            _ => return Err(Error::msg(format!("Packagist HTTP {status}"))),
        };
        strip_nul(&mut body);
        Ok(Reply {
            status,
            body,
            modified: response.header("Last-Modified").map(str::to_owned),
        })
    }
    async fn get(&self, path: &str, params: &[(&str, &str)]) -> Result<Value> {
        let mut url = Url::parse(&format!("https://packagist.org/{path}")).unwrap();
        if !params.is_empty() {
            url.query_pairs_mut().extend_pairs(params);
        }
        let r = self.send(url, None).await?;
        if !r.body.is_object() {
            return Err(Error::msg("Missing Packagist response"));
        }
        Ok(r.body)
    }
    pub async fn next_page(&self, link: &str, path: &str) -> Result<Value> {
        let url = Url::parse(link).map_err(|_| Error::msg("Invalid pagination link"))?;
        if url.scheme() != "https"
            || url.host_str() != Some("packagist.org")
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.path() != path
        {
            return Err(Error::msg("Untrusted pagination link"));
        }
        Ok(self.send(url, None).await?.body)
    }
    pub async fn list(
        &self,
        vendor: Option<&str>,
        kind: Option<&str>,
        fields: &[&str],
    ) -> Result<Value> {
        let mut q = Vec::new();
        if let Some(v) = vendor {
            q.push(("vendor", v));
        }
        if let Some(v) = kind {
            q.push(("type", v));
        }
        for field in fields {
            if !matches!(*field, "type" | "repository" | "abandoned") {
                return Err(Error::msg("Unknown list field"));
            }
            q.push(("fields[]", field));
        }
        self.get("packages/list.json", &q).await
    }
    pub async fn popular(&self, page: u32, size: u32) -> Result<Value> {
        self.get(
            "explore/popular.json",
            &[("page", &page.to_string()), ("per_page", &size.to_string())],
        )
        .await
    }
    pub async fn search(
        &self,
        q: &str,
        tags: &str,
        kind: &str,
        page: u32,
        size: u32,
    ) -> Result<Value> {
        let page = page.to_string();
        let size = size.to_string();
        let params = [
            ("q", q),
            ("tags", tags),
            ("type", kind),
            ("page", &page.to_string()),
            ("per_page", &size.to_string()),
        ];
        self.get(
            "search.json",
            &params
                .into_iter()
                .filter(|(_, v)| !v.is_empty())
                .collect::<Vec<_>>(),
        )
        .await
    }
    pub async fn details(&self, name: &str) -> Result<Option<Value>> {
        package(name)?;
        let url = Url::parse(&format!("https://packagist.org/packages/{name}.json")).unwrap();
        let reply = self.send(url, None).await?;
        if reply.status == 404 {
            return Ok(None);
        }
        if !reply.body.is_object() {
            return Err(Error::msg("Missing Packagist response"));
        }
        Ok(Some(reply.body))
    }
    pub async fn metadata(&self, name: &str, dev: bool, date: Option<&str>) -> Result<Reply> {
        package(name)?;
        let suffix = if dev { "~dev" } else { "" };
        self.send(
            Url::parse(&format!(
                "https://repo.packagist.org/p2/{name}{suffix}.json"
            ))
            .unwrap(),
            date,
        )
        .await
    }
    pub async fn stats(&self, name: &str) -> Result<Value> {
        package(name)?;
        self.get(&format!("packages/{name}/stats.json"), &[]).await
    }
    pub async fn dependents(
        &self,
        name: &str,
        requires: Option<&str>,
        order: &str,
    ) -> Result<Value> {
        package(name)?;
        let mut params = vec![("order_by", order)];
        if let Some(r) = requires {
            params.push(("requires", r));
        }
        self.get(&format!("packages/{name}/dependents.json"), &params)
            .await
    }
    pub async fn changes(&self, since: Option<i64>) -> Result<Value> {
        if let Some(n) = since {
            self.get("metadata/changes.json", &[("since", &n.to_string())])
                .await
        } else {
            self.get("metadata/changes.json", &[]).await
        }
    }
    pub async fn global(&self) -> Result<Value> {
        self.get("statistics.json", &[]).await
    }
    pub async fn advisories(&self, names: &[&str]) -> Result<Value> {
        self.get(
            "api/security-advisories/",
            &names.iter().map(|n| ("packages[]", *n)).collect::<Vec<_>>(),
        )
        .await
    }
    pub async fn updated(&self, since: i64) -> Result<Value> {
        self.get(
            "api/security-advisories/",
            &[("updatedSince", &since.to_string())],
        )
        .await
    }
}
