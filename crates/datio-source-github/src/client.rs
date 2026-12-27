use laravel::http::client;
use laravel::time::ToSpan;
use laravel::{Error, Result};
use serde_json::Value;

use crate::Settings;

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

    pub async fn repository(&self, owner: &str, name: &str) -> Result<Option<Value>> {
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
        match response.status().as_u16() {
            404 => Ok(None),
            200 => response
                .json::<Value>()
                .map(Some)
                .map_err(|_| Error::msg("Invalid GitHub JSON")),
            status => Err(Error::msg(format!(
                "GitHub repository request failed with {status}"
            ))),
        }
    }
}
