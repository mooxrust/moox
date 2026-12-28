use laravel::{Error, Result, db};

use crate::url::parse_repository_url;

#[derive(Clone, Debug, db::FromRow)]
pub struct Order {
    pub id: i64,
    pub host: String,
    pub path: String,
    pub url: String,
}

pub async fn report(raw: &str, reported_from: &str) -> Result<Option<i64>> {
    save(raw, reported_from, 0).await
}

/// Reports an order that is taken before all orders without priority. Later plain reports do not
/// lower it.
pub async fn report_first(raw: &str, reported_from: &str) -> Result<Option<i64>> {
    save(raw, reported_from, 1).await
}

async fn save(raw: &str, reported_from: &str, priority: i32) -> Result<Option<i64>> {
    let Some(parsed) = parse_repository_url(raw) else {
        return Ok(None);
    };
    if reported_from.trim().is_empty() {
        return Err(Error::msg("Repository order needs a reporting source"));
    }
    let host = parsed.host;
    let path = parsed.path;
    let url = parsed.url;
    db::query!(
        "WITH saved AS (
             INSERT INTO repositories.orders (host, path, url, reported_from, priority)
             VALUES ({host}, {path}, {url}, {reported_from}, {priority})
             ON CONFLICT (host, path) DO UPDATE SET
               url = excluded.url,
               priority = greatest(orders.priority, excluded.priority),
               updated_at = now()
             RETURNING id
         ), source AS (
             INSERT INTO repositories.order_sources (order_id, source)
             SELECT id, {reported_from} FROM saved
             ON CONFLICT DO NOTHING
         )
         SELECT id FROM saved"
    )
    .scalar()
    .await
}

/// Takes due orders and reserves them: higher priority first, then those due the longest.
///
/// A reservation lasts one hour and doubles with every attempt that reaches no result, up to 256
/// hours. An order that keeps failing therefore cannot hold up the others.
pub async fn take_due(host: &str, limit: i64) -> Result<Vec<Order>> {
    db::query!(
        "WITH due AS (
             SELECT id, priority, due_at FROM repositories.orders
             WHERE host = {host} AND due_at <= now()
             ORDER BY priority DESC, due_at, id
             LIMIT {limit}
             FOR UPDATE SKIP LOCKED
         ), taken AS (
             UPDATE repositories.orders AS orders
             SET due_at = now() + interval '1 hour' * power(2, least(orders.attempts, 8)),
                 attempts = orders.attempts + 1
             FROM due
             WHERE orders.id = due.id
             RETURNING orders.id, orders.host, orders.path, orders.url, due.priority, due.due_at AS was_due_at
         )
         SELECT id, host, path, url FROM taken ORDER BY priority DESC, was_due_at, id"
    )
    .select_as()
    .await
}

pub async fn mark_fetched(id: i64) -> Result<()> {
    mark(id, "fetched").await
}

pub async fn mark_skipped(id: i64) -> Result<()> {
    mark(id, "skipped").await
}

pub async fn mark_failed(id: i64) -> Result<()> {
    mark(id, "failed").await
}

async fn mark(id: i64, fetch_status: &str) -> Result<()> {
    db::query!(
        "UPDATE repositories.orders
         SET fetched_at = now(), fetch_status = {fetch_status}, attempts = 0,
             due_at = now() + interval '30 days', updated_at = now()
         WHERE id = {id}"
    )
    .statement()
    .await?;
    Ok(())
}
