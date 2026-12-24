use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::control::{self, RetryResult};
use crate::status::FailedJob;

const PAGE: u64 = 25;
const CACHE_FOR: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub connection: String,
    pub queue: String,
    pub error: String,
    pub count: u64,
}

#[derive(Clone, Debug, db::FromRow)]
struct FailedRow {
    id: i64,
    job_id: String,
    connection: String,
    queue: String,
    payload: String,
    error: String,
    failed_at: Timestamp,
}

#[derive(Default)]
struct Cache(Mutex<Option<(Instant, Vec<FailedRow>)>>);

fn cache() -> &'static Cache {
    static CACHE: Cache = Cache(Mutex::new(None));
    &CACHE
}

pub fn invalidate() {
    *cache().0.lock().unwrap_or_else(|error| error.into_inner()) = None;
}

pub async fn summary(grouped: bool) -> laravel::Result<(u64, Vec<FailedJob>, Vec<Group>)> {
    let rows = rows().await?;
    let failed = rows.len() as u64;
    let jobs = rows
        .iter()
        .take(25)
        .map(|row| failed_job(row, false))
        .collect();
    let groups = if grouped { groups(&rows) } else { Vec::new() };
    Ok((failed, jobs, groups))
}

pub async fn list(Query(query): Query<FailedQuery>) -> laravel::Result<Json<Vec<FailedJob>>> {
    let rows = rows().await?;
    let page = query.page.unwrap_or(1).max(1);
    let filtered: Vec<_> = rows
        .iter()
        .filter(|row| {
            query
                .group
                .as_ref()
                .is_none_or(|group| group_id(row) == *group)
                && query
                    .job_id
                    .as_ref()
                    .is_none_or(|job_id| row.job_id == *job_id)
        })
        .collect();
    let start = ((page - 1) * PAGE) as usize;
    Ok(Json(
        filtered
            .into_iter()
            .skip(start)
            .take(PAGE as usize)
            .map(|row| failed_job(row, false))
            .collect(),
    ))
}

pub async fn detail(Params(id): Params<String>) -> laravel::Result<Json<FailedJob>> {
    if !control::valid_id(&id) {
        laravel::abort!(404);
    }
    let Some(row) = rows().await?.into_iter().find(|row| row.job_id == id) else {
        laravel::abort!(404);
    };
    Ok(Json(failed_job(
        &row,
        crate::profile::current().await?.capabilities.diagnostics,
    )))
}

pub async fn retry(Params(id): Params<String>) -> laravel::Result<Json<RetryResult>> {
    if !control::valid_id(&id) {
        laravel::abort!(404);
    }
    let Some(query) = control::failed_query().await? else {
        laravel::abort!(404);
    };
    let ids = job_ids(query.clone().filter(col("job_id").eq(id.as_str()))).await?;
    if ids.is_empty() {
        laravel::abort!(404);
    }
    Ok(Json(control::retry(query, &ids).await?))
}

pub async fn retry_all() -> laravel::Result<Json<RetryResult>> {
    let Some(query) = control::failed_query().await? else {
        return Ok(Json(RetryResult::default()));
    };
    let ids = job_ids(query.clone()).await?;
    Ok(Json(control::retry(query, &ids).await?))
}

pub async fn retry_group(Params(id): Params<String>) -> laravel::Result<Json<RetryResult>> {
    if id.len() != 16 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        laravel::abort!(404);
    }
    let Some(query) = control::failed_query().await? else {
        laravel::abort!(404);
    };
    let ids: Vec<i64> = rows()
        .await?
        .into_iter()
        .filter(|row| group_id(row) == id)
        .map(|row| row.id)
        .collect();
    if ids.is_empty() {
        laravel::abort!(404);
    }
    Ok(Json(control::retry(query, &ids).await?))
}

#[laravel::query]
pub struct FailedQuery {
    pub page: Option<u64>,
    pub group: Option<String>,
    pub job_id: Option<String>,
}

async fn rows() -> laravel::Result<Vec<FailedRow>> {
    {
        let guard = cache().0.lock().unwrap_or_else(|error| error.into_inner());
        if let Some((at, rows)) = &*guard
            && at.elapsed() < CACHE_FOR
        {
            return Ok(rows.clone());
        }
    }
    let Some(query) = control::failed_query().await? else {
        return Ok(Vec::new());
    };
    let rows: Vec<FailedRow> = query
        .order_by(col("failed_at").desc())
        .order_by(col("id").desc())
        .get()
        .await?;
    *cache().0.lock().unwrap_or_else(|error| error.into_inner()) =
        Some((Instant::now(), rows.clone()));
    Ok(rows)
}

async fn job_ids(query: db::Builder) -> laravel::Result<Vec<i64>> {
    let rows: Vec<(i64,)> = query.select(["id"]).order_by("id").get().await?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

fn groups(rows: &[FailedRow]) -> Vec<Group> {
    let mut grouped = BTreeMap::<String, Group>::new();
    for row in rows {
        let id = group_id(row);
        grouped
            .entry(id.clone())
            .and_modify(|group| group.count += 1)
            .or_insert_with(|| Group {
                id,
                name: job_name(&row.payload),
                connection: row.connection.clone(),
                queue: row.queue.clone(),
                error: normalize(&row.error),
                count: 1,
            });
    }
    let mut groups: Vec<_> = grouped.into_values().collect();
    groups.sort_by_key(|group| std::cmp::Reverse(group.count));
    groups
}

fn group_id(row: &FailedRow) -> String {
    fingerprint(&format!(
        "{}\n{}\n{}\n{}",
        row.connection,
        row.queue,
        job_name(&row.payload),
        normalize(&row.error)
    ))
}

fn fingerprint(value: &str) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn normalize(error: &str) -> String {
    let line = error.lines().next().unwrap_or(error).trim();
    let mut text = replace_urls(line);
    text = replace_quoted(&text);
    text = replace_after_for(&text);
    text = replace_scoped_packages(&text);
    text = replace_uuids(&text);
    collapse(&text)
}

fn replace_uuids(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;
    while !rest.is_empty() {
        if uuid_prefix(rest)
            && out
                .chars()
                .last()
                .is_none_or(|character| !character.is_ascii_alphanumeric())
            && rest[36..]
                .chars()
                .next()
                .is_none_or(|character| !character.is_ascii_alphanumeric())
        {
            out.push('#');
            rest = &rest[36..];
            continue;
        }
        let character = rest.chars().next().expect("non-empty");
        out.push(character);
        rest = &rest[character.len_utf8()..];
    }
    out
}

fn uuid_prefix(input: &str) -> bool {
    if input.len() < 36 || !input.is_char_boundary(36) {
        return false;
    }
    input.as_bytes()[..36]
        .iter()
        .enumerate()
        .all(|(offset, byte)| {
            if matches!(offset, 8 | 13 | 18 | 23) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn replace_urls(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;
    while let Some(start) = rest.find("http://").or_else(|| rest.find("https://")) {
        out.push_str(&rest[..start]);
        out.push('#');
        let after = &rest[start..];
        let end = after
            .find(|character: char| {
                character.is_whitespace() || matches!(character, '"' | '\'' | ')' | ',')
            })
            .unwrap_or(after.len());
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

fn replace_quoted(input: &str) -> String {
    let mut out = String::new();
    let mut chars = input.chars().peekable();
    while let Some(character) = chars.next() {
        if matches!(character, '`' | '"' | '\'') {
            let mut quoted = String::new();
            let mut closed = false;
            while let Some(next) = chars.next() {
                if next == character {
                    closed = true;
                    break;
                }
                quoted.push(next);
            }
            if quoted.contains("::") {
                out.push(character);
                out.push_str(&quoted);
                if closed {
                    out.push(character);
                }
            } else {
                out.push('#');
            }
        } else {
            out.push(character);
        }
    }
    out
}

fn replace_after_for(input: &str) -> String {
    let Some(start) = input.find(" for ") else {
        return input.to_owned();
    };
    let value_at = start + 5;
    let rest = &input[value_at..];
    let end = rest.find(':').unwrap_or(rest.len());
    if end == 0 {
        return input.to_owned();
    }
    format!("{}#{}", &input[..value_at], &rest[end..])
}

fn replace_scoped_packages(input: &str) -> String {
    let mut out = String::new();
    let mut chars = input.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '@'
            && chars
                .peek()
                .is_some_and(|next| next.is_ascii_alphanumeric() || *next == '/')
        {
            out.push('#');
            while chars.peek().is_some_and(|next| {
                next.is_ascii_alphanumeric() || matches!(*next, '/' | '@' | '.' | '_' | '-')
            }) {
                chars.next();
            }
        } else {
            out.push(character);
        }
    }
    out
}

fn collapse(input: &str) -> String {
    let mut out = String::new();
    let mut chars = input.chars().peekable();
    let mut spaced = false;
    while let Some(character) = chars.next() {
        if character.is_ascii_digit() {
            while chars.peek().is_some_and(char::is_ascii_digit) {
                chars.next();
            }
            out.push('#');
            spaced = false;
        } else if character.is_whitespace() {
            if !out.is_empty() && !spaced {
                out.push(' ');
                spaced = true;
            }
        } else {
            out.push(character);
            spaced = false;
        }
        if out.len() >= 180 {
            break;
        }
    }
    out.trim().to_owned()
}

fn failed_job(row: &FailedRow, payload: bool) -> FailedJob {
    FailedJob {
        name: job_name(&row.payload),
        job_id: row.job_id.clone(),
        connection: row.connection.clone(),
        queue: row.queue.clone(),
        payload: if payload {
            row.payload.clone()
        } else {
            String::new()
        },
        error: row.error.clone(),
        failed_at: stamp(row.failed_at),
    }
}

fn stamp(value: Timestamp) -> String {
    value.strftime("%Y-%m-%d %H:%M:%S UTC").to_string()
}

fn job_name(payload: &str) -> String {
    serde_json::from_str::<serde_json::Value>(payload)
        .ok()
        .and_then(|value| {
            value
                .get("job")
                .and_then(|job| job.as_str())
                .map(str::to_owned)
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Job".to_owned())
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn package_names_and_urls_do_not_split_groups() {
        assert_eq!(
            normalize(
                "Invalid npm metadata for discord-information: missing field `versions` at line 12 column 4"
            ),
            "Invalid npm metadata for #: missing field # at line # column #"
        );
        assert_eq!(
            normalize(
                "Invalid npm metadata for @spiralscout/react-diagram-builder: missing field `versions` at line 1 column 2"
            ),
            "Invalid npm metadata for #: missing field # at line # column #"
        );
        assert_eq!(
            normalize(
                "the HTTP request to https://api.npmjs.org/downloads/point/last-week/momo-ui returned 404 Not Found: {\"error\":\"package momo-ui not found\"}"
            ),
            "the HTTP request to # returned # Not Found: {#:#}"
        );
        assert_eq!(
            normalize(
                "the HTTP request to https://proxy.golang.org/cached-only/github.com/promonlogicalis/asn1/@v/v0.0.0-20220731214000-7bdca06d0edf.mod returned 404"
            ),
            "the HTTP request to # returned #"
        );
    }

    #[test]
    fn distinct_failures_stay_apart() {
        assert_ne!(
            normalize("Missing metadata"),
            normalize("Missing Packagist response")
        );
        assert_ne!(
            normalize(
                "`datio_source_packagist::jobs::FetchPackage` ran longer than its timeout of 1m"
            ),
            normalize(
                "`datio_source_packagist::jobs::FetchPackageMetadata` ran longer than its timeout of 1m"
            )
        );
        assert_eq!(
            normalize("job 550e8400-e29b-41d4-a716-446655440000 failed"),
            "job # failed"
        );
    }
}
