use laravel::queue::{Queueable, job};
use laravel::{Error, Result, db};
use serde_json::Value;

use crate::Settings;
use crate::client::Github;

pub fn enabled() -> bool {
    laravel::config().section::<Settings>().enabled
}

pub(crate) async fn dispatch_locally() -> Result<()> {
    if !enabled() {
        return Ok(());
    }
    QueueFetches.dispatch().await?;
    Ok(())
}

#[derive(Queueable)]
pub struct QueueFetches;

#[job(queue = "github", unique_for = 1.minutes(), tries = 3, backoff = 30.seconds(), timeout = 2.minutes())]
impl QueueFetches {
    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let limit = i64::from(laravel::config().section::<Settings>().orders_per_job);
        for order in datio_source_repositories::pending("github.com", limit).await? {
            FetchRepository {
                order_id: order.id,
                path: order.path,
            }
            .dispatch()
            .await?;
        }
        Ok(())
    }
}

#[derive(Queueable)]
pub struct FetchRepository {
    pub order_id: i64,
    pub path: String,
}

#[job(queue = "github", tries = 3, backoff = 30.seconds(), timeout = 2.minutes(), unique_for = 10.minutes())]
impl FetchRepository {
    fn unique_id(&self) -> String {
        self.order_id.to_string()
    }

    pub async fn handle(self) -> Result<()> {
        if !enabled() {
            return Ok(());
        }
        let (owner, name) = split_path(&self.path)?;
        let client = laravel::resolve::<Github>().await?;
        match client.repository(owner, name).await? {
            Some(payload) => store(self.order_id, owner, name, payload).await?,
            None => datio_source_repositories::mark_skipped(self.order_id).await?,
        }
        Ok(())
    }
}

fn split_path(path: &str) -> Result<(&str, &str)> {
    path.split_once('/')
        .filter(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/'))
        .ok_or_else(|| Error::msg("GitHub order path must be owner/name"))
}

async fn store(order_id: i64, owner: &str, name: &str, payload: Value) -> Result<()> {
    let github_id = payload.get("id").and_then(Value::as_i64);
    let full_name = payload
        .get("full_name")
        .and_then(Value::as_str)
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| format!("{owner}/{name}"));
    let html_url = text(&payload, "html_url");
    let description = text(&payload, "description");
    let homepage = text(&payload, "homepage");
    let language = text(&payload, "language");
    let license_spdx = payload
        .get("license")
        .and_then(|license| license.get("spdx_id"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let default_branch = text(&payload, "default_branch");
    let stars = payload.get("stargazers_count").and_then(Value::as_i64);
    let forks = payload.get("forks_count").and_then(Value::as_i64);
    let watchers = payload.get("subscribers_count").and_then(Value::as_i64);
    let open_issues = payload.get("open_issues_count").and_then(Value::as_i64);
    let archived = payload.get("archived").and_then(Value::as_bool);
    let disabled = payload.get("disabled").and_then(Value::as_bool);
    let fork = payload.get("fork").and_then(Value::as_bool);
    let pushed_at = text(&payload, "pushed_at");
    let source_created_at = text(&payload, "created_at");
    let source_updated_at = text(&payload, "updated_at");
    db::query!(
        "INSERT INTO github.repositories (
             order_id, github_id, owner, name, full_name, html_url, description, homepage, language,
             license_spdx, default_branch, stars, forks, watchers, open_issues, archived, disabled, fork,
             pushed_at, source_created_at, source_updated_at, fetched_at, data
         ) VALUES (
             {order_id}, {github_id}, {owner}, {name}, {full_name}, {html_url}, {description}, {homepage}, {language},
             {license_spdx}, {default_branch}, {stars}, {forks}, {watchers}, {open_issues}, {archived}, {disabled}, {fork},
             {pushed_at}::timestamptz, {source_created_at}::timestamptz, {source_updated_at}::timestamptz, now(), {payload}::jsonb
         )
         ON CONFLICT (full_name) DO UPDATE SET
             order_id = excluded.order_id,
             github_id = excluded.github_id,
             html_url = excluded.html_url,
             description = excluded.description,
             homepage = excluded.homepage,
             language = excluded.language,
             license_spdx = excluded.license_spdx,
             default_branch = excluded.default_branch,
             stars = excluded.stars,
             forks = excluded.forks,
             watchers = excluded.watchers,
             open_issues = excluded.open_issues,
             archived = excluded.archived,
             disabled = excluded.disabled,
             fork = excluded.fork,
             pushed_at = excluded.pushed_at,
             source_created_at = excluded.source_created_at,
             source_updated_at = excluded.source_updated_at,
             fetched_at = now(),
             data = excluded.data,
             updated_at = now()"
    )
    .statement()
    .await?;
    datio_source_repositories::mark_fetched(order_id).await
}

fn text(payload: &Value, key: &str) -> Option<String> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
