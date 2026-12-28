use laravel::http::client;
use laravel::time::ToSpan;
use laravel::{Error, Result};
use serde_json::Value;

use crate::Settings;

#[derive(Clone, Debug, Default)]
pub struct Limit {
    pub remaining: Option<i64>,
    pub reset_at: Option<i64>,
    pub retry_after: Option<i64>,
}

pub enum Fetch {
    Found { payload: Value, limit: Limit },
    Missing { limit: Limit },
    Limited { limit: Limit },
    Unauthorized,
    Failed,
}

pub struct Github {
    http: client::Client,
    settings: Settings,
}

impl Github {
    pub fn new(settings: Settings) -> Result<Self> {
        settings.validate()?;
        let http = client::Client::new()
            .user_agent(&settings.agent)
            .timeout(i64::from(settings.timeout).seconds());
        Ok(Self { http, settings })
    }

    pub async fn repository(&self, owner: &str, name: &str) -> Result<Reply> {
        let url = format!("https://api.github.com/repos/{owner}/{name}");
        let mut request = self
            .http
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if !self.settings.token.is_empty() {
            request = request.header("Authorization", format!("Bearer {}", self.settings.token));
        }
        let result = request.await;
        let response = match &result {
            Ok(response) => response,
            Err(error) => error
                .response()
                .ok_or_else(|| Error::msg("GitHub transport error"))?,
        };
        let text = response.text();
        Ok(Reply {
            status: response.status().as_u16(),
            limit: Limit {
                remaining: header_i64(response.header("X-RateLimit-Remaining")),
                reset_at: header_i64(response.header("X-RateLimit-Reset")),
                retry_after: header_i64(response.header("Retry-After")),
            },
            body: serde_json::from_str(&text)
                .ok()
                .or_else(|| (!text.is_empty()).then(|| Value::String(text.into_owned()))),
        })
    }
}

/// One answer from GitHub, whatever its status. A body that is not JSON is kept as a string.
pub struct Reply {
    pub status: u16,
    pub body: Option<Value>,
    limit: Limit,
}

impl Reply {
    pub fn outcome(self) -> Result<Fetch> {
        let Self {
            status,
            body,
            limit,
        } = self;
        match status {
            404 => Ok(Fetch::Missing { limit }),
            200 => body
                .filter(Value::is_object)
                .map(|payload| Fetch::Found { payload, limit })
                .ok_or_else(|| Error::msg("Invalid GitHub JSON")),
            429 => Ok(Fetch::Limited { limit }),
            403 if forbidden_rate_limited(&limit, body.as_ref()) => Ok(Fetch::Limited { limit }),
            401 => Ok(Fetch::Unauthorized),
            500..=599 => Err(Error::msg(format!(
                "GitHub repository request failed with {status}"
            ))),
            _ => Ok(Fetch::Failed),
        }
    }
}

fn header_i64(value: Option<&str>) -> Option<i64> {
    value.and_then(|value| value.trim().parse().ok())
}

fn forbidden_rate_limited(limit: &Limit, body: Option<&Value>) -> bool {
    limit.remaining == Some(0)
        || limit.retry_after.is_some()
        || body.is_some_and(|body| body.to_string().to_ascii_lowercase().contains("rate limit"))
}
