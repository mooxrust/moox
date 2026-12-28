use laravel::queue::{Queueable, job};
use laravel::{Error, Result, db};
use serde_json::Value;

use crate::Settings;
use crate::client::{Fetch, Github, Limit};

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
        if !enabled() || paused().await? {
            return Ok(());
        }
        let settings = laravel::config().section::<Settings>().clone();
        let mut limit = i64::from(settings.orders_per_job);
        if settings.token.is_empty() {
            limit = 1;
        }
        for order in datio_source_repositories::take_due("github.com", limit).await? {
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
        if !enabled() || paused().await? {
            return Ok(());
        }
        let (owner, name) = split_path(&self.path)?;
        let client = laravel::resolve::<Github>().await?;
        match client.repository(owner, name).await? {
            Fetch::Found { payload, limit } => {
                store(self.order_id, owner, name, payload).await?;
                observe(&limit).await?;
            }
            Fetch::Missing { limit } => {
                datio_source_repositories::mark_skipped(self.order_id).await?;
                observe(&limit).await?;
            }
            Fetch::Limited { limit } => pause(&limit).await?,
            Fetch::Unauthorized => pause_unauthorized().await?,
            Fetch::Failed => {
                datio_source_repositories::mark_failed(self.order_id).await?;
            }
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
    let payload = repository_fields(payload);
    let github_id = payload
        .get("id")
        .and_then(Value::as_i64)
        .ok_or_else(|| Error::msg("GitHub repository payload needs an id"))?;
    let full_name = payload
        .get("full_name")
        .and_then(Value::as_str)
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| format!("{owner}/{name}"));
    let (owner, name) = split_path(&full_name)?;
    let owner = owner.to_owned();
    let name = name.to_owned();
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
    let repository_id = db::query!(
        "INSERT INTO github.repositories (
             github_id, owner, name, full_name, html_url, description, homepage, language,
             license_spdx, default_branch, stars, forks, watchers, open_issues, archived, disabled, fork,
             pushed_at, source_created_at, source_updated_at, fetched_at, data
         ) VALUES (
             {github_id}, {owner}, {name}, {full_name}, {html_url}, {description}, {homepage}, {language},
             {license_spdx}, {default_branch}, {stars}, {forks}, {watchers}, {open_issues}, {archived}, {disabled}, {fork},
             {pushed_at}::timestamptz, {source_created_at}::timestamptz, {source_updated_at}::timestamptz, now(), {payload}::jsonb
         )
         ON CONFLICT (github_id) DO UPDATE SET
             owner = excluded.owner,
             name = excluded.name,
             full_name = excluded.full_name,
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
             updated_at = now()
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| Error::msg("GitHub repository upsert returned no id"))?;
    db::query!(
        "INSERT INTO github.order_links (order_id, repository_id)
         VALUES ({order_id}, {repository_id})
         ON CONFLICT (order_id) DO UPDATE SET repository_id = excluded.repository_id"
    )
    .statement()
    .await?;
    datio_source_repositories::mark_fetched(order_id).await
}

/// The repository fields that are stored. Everything else is dropped, above all the owner,
/// organization and parent objects that describe accounts.
const STORED_FIELDS: &[&str] = &[
    "id",
    "node_id",
    "full_name",
    "html_url",
    "description",
    "homepage",
    "language",
    "license",
    "topics",
    "default_branch",
    "visibility",
    "size",
    "stargazers_count",
    "forks_count",
    "subscribers_count",
    "network_count",
    "open_issues_count",
    "archived",
    "disabled",
    "fork",
    "is_template",
    "mirror_url",
    "has_issues",
    "has_projects",
    "has_downloads",
    "has_wiki",
    "has_pages",
    "has_discussions",
    "pushed_at",
    "created_at",
    "updated_at",
];

fn repository_fields(mut payload: Value) -> Value {
    if let Value::Object(fields) = &mut payload {
        fields.retain(|key, _| STORED_FIELDS.contains(&key.as_str()));
    }
    strip_nuls(&mut payload);
    payload
}

// Postgres rejects NUL in TEXT and in JSONB.
fn strip_nuls(value: &mut Value) {
    match value {
        Value::String(text) => text.retain(|character| character != '\0'),
        Value::Array(items) => items.iter_mut().for_each(strip_nuls),
        Value::Object(fields) => fields.values_mut().for_each(strip_nuls),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

async fn paused() -> Result<bool> {
    db::query!("SELECT paused_until IS NOT NULL AND paused_until > now() FROM github.sync_state")
        .scalar::<bool>()
        .await
        .map(|value| value.unwrap_or(false))
}

async fn observe(limit: &Limit) -> Result<()> {
    if limit.remaining == Some(0) {
        pause(limit).await?;
    }
    Ok(())
}

async fn pause(limit: &Limit) -> Result<()> {
    pause_for(wait_seconds(limit)).await
}

async fn pause_unauthorized() -> Result<()> {
    if !paused().await? {
        tracing::warn!("GitHub authentication failed; pausing fetch dispatch");
    }
    pause_for(3600).await
}

async fn pause_for(seconds: i64) -> Result<()> {
    db::query!(
        "UPDATE github.sync_state
         SET paused_until = GREATEST(paused_until, now() + ({seconds} * interval '1 second'))"
    )
    .statement()
    .await?;
    Ok(())
}

fn wait_seconds(limit: &Limit) -> i64 {
    if let Some(retry_after) = limit.retry_after {
        return retry_after.max(1);
    }
    if let Some(reset_at) = limit.reset_at {
        return (reset_at - laravel::now().timestamp().as_second()).max(1);
    }
    60
}

fn text(payload: &Value, key: &str) -> Option<String> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use laravel::testing::prelude::*;

    use super::*;

    fn create() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(datio_source_repositories::RepositoriesProvider);
                providers.add(crate::GithubProvider);
            })
            .refresh_database()
            .with_envs([
                ("QUEUE_CONNECTION", "sync"),
                ("CACHE_STORE", "memory"),
                ("DB_CONNECTION", "postgres"),
                ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
            ])
            .create()
    }

    async fn paused_minutes() -> i32 {
        db::query!(
            "SELECT round(extract(epoch FROM paused_until - now()) / 60)::integer
             FROM github.sync_state"
        )
        .scalar::<i32>()
        .await
        .unwrap()
        .unwrap()
    }

    #[laravel::test(app = create)]
    async fn a_shorter_wait_keeps_the_longer_pause(app: Application) {
        let _ = &app;
        let wait = |seconds| Limit {
            retry_after: Some(seconds),
            ..Limit::default()
        };
        pause(&wait(600)).await.unwrap();
        assert_eq!(paused_minutes().await, 10);
        pause_unauthorized().await.unwrap();
        pause(&wait(1)).await.unwrap();
        assert_eq!(paused_minutes().await, 60);
    }
}
