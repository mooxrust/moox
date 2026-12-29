use laravel::time::{Dates, Timestamp, ToSpan};
use laravel::{Error, Result, db};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::jobs::Package;
use crate::registry::{ChangePage, Downloads, Packument};

pub(crate) async fn sequence() -> Result<i64> {
    db::query!("SELECT sequence FROM npm_registry.sync_state")
        .scalar()
        .await?
        .ok_or_else(|| Error::msg("Missing npm catalog state"))
}

pub(crate) async fn save_page(previous: i64, page: &ChangePage, caught_up: bool) -> Result<bool> {
    let changes = as_json(
        page.results
            .iter()
            .map(|change| {
                serde_json::json!({
                    "name": change.name, "sequence": change.sequence,
                    "deleted": change.deleted, "extra": change.extra,
                })
            })
            .collect::<Vec<_>>(),
    )?;
    let cursor = page.last_seq;
    let polled_at = laravel::now().timestamp();

    db::transaction(async |_| {
        let current: Option<i64> = db::query!("SELECT sequence FROM npm_registry.sync_state FOR UPDATE")
            .scalar()
            .await?;
        if current != Some(previous) {
            return Ok(false);
        }
        db::query!(
            "WITH changes AS (
               SELECT DISTINCT ON (name) name, sequence, deleted, extra
               FROM jsonb_to_recordset({changes}::jsonb) r(name text,sequence bigint,deleted boolean,extra jsonb)
               ORDER BY name, sequence DESC
             ), changed AS (
               INSERT INTO npm_registry.packages (name, sequence, deleted, details_pending, change_extra)
               SELECT name,sequence,deleted,NOT deleted,extra FROM changes
               ON CONFLICT (name) DO UPDATE SET sequence=excluded.sequence, deleted=excluded.deleted,
                 change_extra=excluded.change_extra,
                 details_pending=NOT excluded.deleted, details_after='-infinity',
                 refreshed_at=CASE WHEN excluded.deleted THEN NULL ELSE packages.refreshed_at END,
                 version_count=CASE WHEN excluded.deleted THEN 0 ELSE packages.version_count END,
                 description=CASE WHEN excluded.deleted THEN NULL ELSE packages.description END,
                 latest=CASE WHEN excluded.deleted THEN NULL ELSE packages.latest END,
                 maintainers=CASE WHEN excluded.deleted THEN '[]'::jsonb ELSE packages.maintainers END,
                 downloads=CASE WHEN excluded.deleted THEN NULL ELSE packages.downloads END,
                 downloads_start=CASE WHEN excluded.deleted THEN NULL ELSE packages.downloads_start END,
                 downloads_end=CASE WHEN excluded.deleted THEN NULL ELSE packages.downloads_end END,
                 downloads_checked_at=CASE WHEN excluded.deleted THEN NULL ELSE packages.downloads_checked_at END
               WHERE excluded.sequence > packages.sequence RETURNING id,deleted
             )
             DELETE FROM npm_registry.versions WHERE package_id IN (SELECT id FROM changed WHERE deleted)"
        )
        .statement()
        .await?;
        db::query!(
            "UPDATE npm_registry.sync_state SET sequence={cursor}, caught_up={caught_up}, last_poll_at={polled_at}"
        )
        .statement()
        .await?;
        Ok(true)
    })
    .await
}

#[derive(Serialize)]
struct Version {
    version: String,
    published_at: Option<Timestamp>,
    metadata: Map<String, Value>,
}

pub(crate) async fn save_package(package: &Package, document: Packument) -> Result<()> {
    if package.name != document.name {
        return Err(Error::msg("npm returned metadata for a different package"));
    }
    let maintainers = as_json(
        document
            .rest
            .get("maintainers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|row| row["name"].as_str())
            .collect::<Vec<_>>(),
    )?;
    let latest = document
        .rest
        .get("dist-tags")
        .and_then(|tags| tags["latest"].as_str())
        .map(str::to_owned)
        .map(strip_nuls_from_string);
    let description = document
        .rest
        .get("description")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .map(strip_nuls_from_string);
    let time = as_json(&document.time)?;
    let mut full = document.rest;
    full.insert("name".to_owned(), Value::String(document.name.clone()));
    let mut full = Value::Object(full);
    strip_nuls(&mut full);
    let versions = document
        .versions
        .into_iter()
        .map(|(version, record)| {
            let Value::Object(metadata) = record else {
                return Err(Error::msg("Invalid version in npm metadata"));
            };
            let published_at = document
                .time
                .get(&version)
                .and_then(Value::as_str)
                .and_then(|date| date.parse().ok());
            Ok(Version {
                version,
                published_at,
                metadata,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let version_count =
        i64::try_from(versions.len()).map_err(|error| Error::msg(error.to_string()))?;
    let versions = as_json(versions)?;
    let Package { id, sequence, .. } = package;
    let refreshed_at = laravel::now().timestamp();

    db::transaction(async |_| {
        let package_is_current = db::query!(
            "UPDATE npm_registry.packages SET description={description}, latest={latest}, maintainers={maintainers}, document={full}, time={time},
                 version_count={version_count}, details_pending=false, refreshed_at={refreshed_at}
             WHERE id={id} AND sequence={sequence} AND NOT deleted AND details_pending"
        ).statement().await?.rows_affected() != 0;
        if !package_is_current {
            return Ok(());
        }
        db::query!(
            "INSERT INTO npm_registry.versions (package_id,version,published_at,metadata)
             SELECT {id},version,published_at,metadata
             FROM jsonb_to_recordset({versions}::jsonb) r(version text,published_at timestamptz,metadata jsonb)
             ON CONFLICT (package_id,version) DO UPDATE SET published_at=excluded.published_at,metadata=excluded.metadata
             WHERE (versions.published_at,versions.metadata) IS DISTINCT FROM (excluded.published_at,excluded.metadata)"
        ).statement().await?;
        db::query!(
            "DELETE FROM npm_registry.versions WHERE package_id={id} AND NOT EXISTS (
               SELECT 1 FROM jsonb_to_recordset({versions}::jsonb) r(version text) WHERE r.version=versions.version
             )"
        ).statement().await?;
        Ok(())
    }).await?;
    if let Some(repository) = repository_url(&full) {
        datio_source_repositories::report(&repository, "npm").await?;
    }
    Ok(())
}

pub(crate) fn repository_url(document: &Value) -> Option<String> {
    match document.get("repository") {
        Some(Value::String(url)) => Some(url.clone()),
        Some(Value::Object(repository)) => repository
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_owned),
        Some(Value::Array(repositories)) => repositories.iter().find_map(repository_url_value),
        _ => None,
    }
}

fn repository_url_value(value: &Value) -> Option<String> {
    match value {
        Value::String(url) => Some(url.clone()),
        Value::Object(repository) => repository
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_owned),
        _ => None,
    }
}

pub(crate) async fn mark_deleted(package: &Package) -> Result<()> {
    let Package { id, sequence, .. } = package;
    db::transaction(async |_| {
        db::query!(
            "UPDATE npm_registry.packages SET deleted=true, details_pending=false, refreshed_at=NULL,
                 version_count=0, description=NULL, latest=NULL, maintainers='[]'::jsonb, downloads=NULL
             WHERE id={id} AND sequence={sequence}"
        )
        .statement()
        .await?;
        db::query!("DELETE FROM npm_registry.versions WHERE package_id={id}")
            .statement()
            .await?;
        Ok(())
    })
    .await
}

pub(crate) async fn defer_details(package: &Package) -> Result<()> {
    let after = laravel::now().plus(1.hours()).timestamp();
    let Package { id, sequence, .. } = package;
    db::query!(
        "UPDATE npm_registry.packages SET details_after={after}
         WHERE id={id} AND sequence={sequence} AND NOT deleted AND details_pending"
    )
    .statement()
    .await?;
    Ok(())
}

/// Records once that every package known at this point has been fetched or tried.
/// A package whose first fetch failed is retried hourly and does not hold this up.
/// Later changes are regular work and do not reopen the initialization.
pub(crate) async fn finalize() -> Result<()> {
    let finalized_at = laravel::now().timestamp();
    db::query!(
        "UPDATE npm_registry.sync_state SET finalized_at={finalized_at}
         WHERE finalized_at IS NULL AND caught_up AND NOT EXISTS (
             SELECT 1 FROM npm_registry.packages
             WHERE NOT deleted AND details_pending AND refreshed_at IS NULL AND details_after='-infinity'
         )"
    )
    .statement()
    .await?;
    Ok(())
}

pub(crate) async fn save_downloads(id: i64, data: Option<Downloads>) -> Result<()> {
    let downloads = data.as_ref().map(|reply| reply.downloads);
    let start = data.as_ref().map(|reply| reply.start);
    let end = data.as_ref().map(|reply| reply.end);
    let raw = data.as_ref().map(|reply| {
        let mut raw = reply.extra.clone();
        raw.insert("downloads".to_owned(), reply.downloads.into());
        raw.insert("start".to_owned(), reply.start.to_string().into());
        raw.insert("end".to_owned(), reply.end.to_string().into());
        raw.insert("package".to_owned(), reply.package.clone().into());
        let mut raw = Value::Object(raw);
        strip_nuls(&mut raw);
        raw
    });
    let checked_at = laravel::now().timestamp();
    db::query!(
        "UPDATE npm_registry.packages SET downloads_checked_at={checked_at},
             downloads=coalesce({downloads},downloads), downloads_start=coalesce({start},downloads_start),
             downloads_end=coalesce({end},downloads_end), downloads_raw=coalesce({raw},downloads_raw)
         WHERE id={id} AND NOT deleted"
    )
    .statement()
    .await?;
    // A reply that covers a single day is the previous day's count and is kept
    // as history; wider periods are only a current total.
    if let Some(reply) = data.as_ref()
        && reply.start == reply.end
    {
        let day = reply.start;
        let counted = reply.downloads;
        db::query!(
            "INSERT INTO npm_registry.package_downloads (package_id, date, downloads)
             SELECT id, {day}, {counted} FROM npm_registry.packages WHERE id={id} AND NOT deleted
             ON CONFLICT (package_id, date) DO UPDATE SET downloads=excluded.downloads"
        )
        .statement()
        .await?;
    }
    Ok(())
}

fn as_json(value: impl Serialize) -> Result<Value> {
    let mut value = serde_json::to_value(value).map_err(|error| Error::msg(error.to_string()))?;
    strip_nuls(&mut value);
    Ok(value)
}

// npm packuments occasionally carry `\u0000` in strings (READMEs, descriptions,
// odd version metadata). Postgres rejects NUL in TEXT and in JSONB, so strip
// it from everything that goes into the database.
fn strip_nuls(value: &mut Value) {
    match value {
        Value::String(text) => strip_nuls_in_place(text),
        Value::Array(items) => items.iter_mut().for_each(strip_nuls),
        Value::Object(map) => {
            if map.keys().any(|key| key.contains('\0')) {
                let rekeyed = std::mem::take(map)
                    .into_iter()
                    .map(|(key, mut value)| {
                        strip_nuls(&mut value);
                        (strip_nuls_from_string(key), value)
                    })
                    .collect();
                *map = rekeyed;
            } else {
                map.values_mut().for_each(strip_nuls);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

fn strip_nuls_from_string(mut text: String) -> String {
    strip_nuls_in_place(&mut text);
    text
}

fn strip_nuls_in_place(text: &mut String) {
    if text.contains('\0') {
        text.retain(|character| character != '\0');
    }
}

#[cfg(test)]
mod tests {
    use super::{as_json, strip_nuls, strip_nuls_from_string};
    use serde_json::json;

    #[test]
    fn strip_nuls_cleans_strings_arrays_and_object_keys() {
        let mut value = json!({
            "name\u{0}x": "hello\u{0}world",
            "nested": ["a\u{0}b", {"inner\u{0}key": "v\u{0}"}],
            "n": 1,
            "null": null
        });
        strip_nuls(&mut value);
        assert_eq!(
            value,
            json!({
                "namex": "helloworld",
                "nested": ["ab", {"innerkey": "v"}],
                "n": 1,
                "null": null
            })
        );
    }

    #[test]
    fn strip_nuls_from_string_removes_every_nul() {
        assert_eq!(strip_nuls_from_string("a\u{0}b\u{0}c".to_owned()), "abc");
        assert_eq!(strip_nuls_from_string("clean".to_owned()), "clean");
    }

    #[test]
    fn as_json_sanitises_serialised_values() {
        let value = as_json(vec!["a\u{0}b".to_owned(), "cd".to_owned()]).expect("serialises");
        assert_eq!(value, json!(["ab", "cd"]));
    }
}
