use crate::client::package;
use laravel::{
    Error, Result,
    db::{self, AssertSqlSafe},
};
use serde_json::{Value, json};

pub fn invalid() -> Error {
    Error::msg("Incomplete Packagist response")
}
pub fn text(v: &Value) -> Result<&str> {
    v.as_str().filter(|s| !s.is_empty()).ok_or_else(invalid)
}
pub fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(invalid)
}

// Only constants supply column names. A missing property leaves its existing value untouched.
async fn save(table: &str, identity: &str, fields: &str, row: Value) -> Result<i64> {
    let mut columns = Vec::new();
    let mut changes = Vec::new();
    for key in fields.split_whitespace() {
        if row.get(key).is_some() {
            columns.push(key);
            if key == "data" && table == "versions" {
                let mut existing = "versions.data".to_owned();
                for field in ["suggest", "license"] {
                    if row.get(field).is_some() {
                        existing.push_str(&format!(" - '{field}'"));
                    }
                }
                changes.push(format!("data=({existing}) || excluded.data"));
            } else if key == "data" && table != "download_statistics" {
                changes.push(format!("data={table}.data || excluded.data"));
            } else {
                changes.push(format!("{key}=excluded.{key}"));
            }
        }
    }
    if matches!(
        table,
        "packages" | "versions" | "maintainers" | "security_advisories"
    ) {
        changes.push("updated_at=now()".into());
    }
    if matches!(
        table,
        "packages" | "versions" | "dependents" | "download_statistics" | "security_advisories"
    ) {
        changes.push("fetched_at=now()".into());
    }
    if row.get("data").is_some_and(|data| !data.is_object()) {
        return Err(invalid());
    }
    let names = columns.join(",");
    let query = format!(
        "insert into packagist.{table} ({names})
         select {names} from jsonb_populate_record(null::packagist.{table},$1::jsonb)
         on conflict ({identity}) do update set {} returning id",
        changes.join(",")
    );
    db::default_connection()?
        .query(AssertSqlSafe(query))
        .bind(row)
        .scalar::<i64>()
        .await?
        .ok_or_else(invalid)
}
fn map(raw: &Value, keys: &str) -> Result<Value> {
    let mut result = json!({});
    let mut rest = raw.as_object().ok_or_else(invalid)?.clone();
    for key in keys.split_whitespace() {
        if let Some(v) = rest.remove(key) {
            result[key.replace('-', "_")] = v.clone();
            if v.is_null() {
                rest.insert(key.into(), v);
            }
        }
    }
    if let Some(v) = rest.remove("abandoned") {
        result["abandoned"] = match &v {
            Value::String(_) => json!(true),
            Value::Bool(_) | Value::Null => v.clone(),
            _ => return Err(invalid()),
        };
        result["replacement_package"] = if v.is_string() { v } else { Value::Null };
    }
    result["data"] = Value::Object(rest);
    Ok(result)
}
fn counts(row: &mut Value, v: &Value) {
    for key in ["total", "daily", "monthly"] {
        if let Some(value) = v.get(key) {
            row[format!("downloads_{key}")] = value.clone();
        }
    }
    if v.is_number() {
        row["downloads_total"] = v.clone();
    }
}
pub async fn ensure(name: &str) -> Result<i64> {
    let (vendor, short) = package(name)?;
    db::query!(
        "insert into packagist.packages(name,vendor,package_name) values({name},{vendor},{short})
        on conflict(name) do update set name=excluded.name returning id"
    )
    .scalar()
    .await?
    .ok_or_else(invalid)
}
pub async fn summary(name: &str, raw: &Value) -> Result<i64> {
    let (vendor, short) = package(name)?;
    let mut row = map(
        raw,
        "name description type repository url language favers github_stars github_watchers github_forks github_open_issues dependents suggesters",
    )?;
    row["name"] = json!(name);
    row["vendor"] = json!(vendor);
    row["package_name"] = json!(short);
    row["deleted_at"] = Value::Null;
    counts(&mut row, &raw["downloads"]);
    for (from, to) in [
        ("time", "source_created_at"),
        ("updated_at", "source_updated_at"),
    ] {
        if let Some(v) = raw.get(from) {
            row[to] = v.clone();
        }
    }
    for key in ["versions", "maintainers"] {
        row["data"].as_object_mut().unwrap().remove(key);
    }
    let id = save(
        "packages",
        "name",
        "name vendor package_name description type repository url language abandoned replacement_package
         downloads_total downloads_monthly downloads_daily favers github_stars github_watchers github_forks
         github_open_issues dependents suggesters source_created_at source_updated_at deleted_at data",
        row,
    )
    .await?;
    if let Some(repository) = raw.get("repository").and_then(Value::as_str) {
        datio_source_repositories::report(repository, "packagist").await?;
    }
    Ok(id)
}
pub async fn details(name: &str, raw: &Value) -> Result<()> {
    if raw["name"] != name {
        return Err(invalid());
    }
    let versions = optional_collection(&raw["versions"])?;
    let maintainers = optional_list(&raw["maintainers"])?;
    let id = summary(name, raw).await?;
    db::query!("update packagist.packages set details_fetched_at=now() where id={id}")
        .statement()
        .await?;
    db::query!("delete from packagist.package_maintainer where package_id={id}")
        .statement()
        .await?;
    for person in maintainers {
        text(&person["name"])?;
        let row = map(person, "name avatar_url profile_url")?;
        let mid = save(
            "maintainers",
            "name",
            "name avatar_url profile_url data",
            row,
        )
        .await?;
        db::query!(
            "insert into packagist.package_maintainer values({id},{mid}) on conflict do nothing"
        )
        .statement()
        .await?;
    }
    for (key, value) in versions {
        let mut v = value.clone();
        if !v.is_object() {
            return Err(invalid());
        }
        if v.get("version").is_none() {
            v["version"] = json!(key);
        }
        let label = text(&v["version"])?;
        let dev = label.starts_with("dev-") || label.ends_with("-dev");
        if label != key {
            v["upstream_version_key"] = json!(key);
        }
        version(id, &v, dev).await?;
    }
    Ok(())
}
// PHP encodes an empty map as `[]`, and packages without versions or maintainers are valid.
fn optional_collection(value: &Value) -> Result<serde_json::Map<String, Value>> {
    match value {
        Value::Null => Ok(Default::default()),
        Value::Array(rows) if rows.is_empty() => Ok(Default::default()),
        Value::Object(map) => Ok(map.clone()),
        _ => Err(invalid()),
    }
}
fn optional_list(value: &Value) -> Result<&[Value]> {
    match value {
        Value::Null => Ok(&[]),
        Value::Object(map) if map.is_empty() => Ok(&[]),
        Value::Array(rows) => Ok(rows),
        _ => Err(invalid()),
    }
}
pub async fn version(package_id: i64, raw: &Value, dev: bool) -> Result<i64> {
    text(&raw["version"])?;
    let mut row = map(
        raw,
        "version version_normalized description type homepage time published-time default-branch installation-source
         target-dir notification-url minimum-stability prefer-stable autoload autoload-dev include-path extra bin
         scripts scripts-descriptions scripts-aliases config archive repositories support funding",
    )?;
    row["package_id"] = json!(package_id);
    row["development"] = json!(dev);
    row["deleted_at"] = Value::Null;
    for source in ["source", "dist"] {
        for key in ["type", "url", "reference", "shasum"] {
            if let Some(v) = raw[source].get(key) {
                row[format!("{source}_{key}")] = v.clone();
            }
        }
    }
    if let Some(v) = raw["extra"].get("branch-alias") {
        row["branch_alias"] = v.clone();
    }
    let kinds = [
        "require",
        "require-dev",
        "replace",
        "provide",
        "suggest",
        "conflict",
    ];
    // Free-form suggestions and named license URLs have no lossless relational mapping.
    let suggestion_list = raw["suggest"].is_array();
    let license_map = raw["license"].is_object();
    for k in kinds.into_iter().chain(["authors", "keywords", "license"]) {
        if matches!(k, "suggest" | "license") && raw.get(k).is_some() {
            row[k] = Value::Bool(true);
        }
        if (k == "suggest" && suggestion_list) || (k == "license" && license_map) {
            continue;
        }
        row["data"].as_object_mut().unwrap().remove(k);
    }
    let id = save(
        "versions",
        "package_id,version",
        "package_id version version_normalized description type homepage time published_time default_branch
         source_type source_url source_reference dist_type dist_url dist_reference dist_shasum installation_source
         target_dir notification_url minimum_stability prefer_stable autoload autoload_dev include_path extra bin
         scripts scripts_descriptions scripts_aliases config archive repositories support funding branch_alias
         abandoned replacement_package development deleted_at data",
        row,
    )
    .await?;
    for kind in kinds {
        let Some(deps) = raw.get(kind) else { continue };
        let deps = if deps == &json!([]) || (kind == "suggest" && suggestion_list) {
            json!({})
        } else {
            deps.clone()
        };
        if !deps
            .as_object()
            .ok_or_else(invalid)?
            .values()
            .all(Value::is_string)
        {
            return Err(invalid());
        }
        db::query!(
            "insert into packagist.dependencies(version_id,name,requirement,type)
            select {id},key,value,{kind} from jsonb_each_text({deps}::jsonb)
            on conflict(version_id,name,type) do update set requirement=excluded.requirement,updated_at=now()"
        )
        .statement()
        .await?;
        db::query!(
            "delete from packagist.dependencies where version_id={id} and type={kind}
            and not jsonb_exists({deps}::jsonb,name)"
        )
        .statement()
        .await?;
    }
    if let Some(authors) = raw.get("authors") {
        let authors = array(authors)?;
        for (i, author) in authors.iter().enumerate() {
            let author = if author == &json!([]) {
                &json!({})
            } else {
                author
            };
            let mut r = map(author, "name email homepage role")?;
            r["version_id"] = json!(id);
            r["position"] = json!(i);
            save(
                "version_authors",
                "version_id,position",
                "version_id position name email homepage role data",
                r,
            )
            .await?;
        }
        let len = authors.len() as i64;
        db::query!(
            "delete from packagist.version_authors where version_id={id} and position>={len}"
        )
        .statement()
        .await?;
    }
    for key in ["license", "keywords"] {
        let Some(values) = raw.get(key) else { continue };
        let labels = if key == "license" && license_map {
            Vec::new()
        } else if values.is_string() {
            vec![values.clone()]
        } else {
            array(values)?.clone()
        };
        if key == "license" {
            db::query!("delete from packagist.version_license where version_id={id}")
                .statement()
                .await?;
        } else {
            db::query!("delete from packagist.version_keyword where version_id={id}")
                .statement()
                .await?;
        }
        for label in labels {
            let Some(name) = label.as_str().filter(|name| !name.is_empty()) else {
                continue;
            };
            if key == "license" {
                db::query!(
                    "with l as (insert into packagist.licenses(name) values({name})
                    on conflict(name) do update set name=excluded.name returning id)
                    insert into packagist.version_license select {id},id from l on conflict do nothing"
                )
                .statement()
                .await?;
            } else {
                db::query!(
                    "with k as (insert into packagist.keywords(name) values({name})
                    on conflict(name) do update set name=excluded.name returning id)
                    insert into packagist.version_keyword select {id},id from k on conflict do nothing"
                )
                .statement()
                .await?;
            }
        }
    }
    Ok(id)
}
pub async fn advisory(raw: &Value) -> Result<()> {
    text(&raw["advisoryId"])?;
    text(&raw["packageName"])?;
    let mut row = map(raw, "title link cve severity sources")?;
    for (from, to) in [
        ("advisoryId", "advisory_id"),
        ("packageName", "package_name"),
        ("affectedVersions", "affected_versions"),
        ("reportedAt", "reported_at"),
        ("composerRepository", "composer_repository"),
    ] {
        if let Some(v) = raw.get(from) {
            row[to] = v.clone();
        }
    }
    save("security_advisories","advisory_id","advisory_id package_name title link cve affected_versions reported_at composer_repository severity sources data",row).await?;
    Ok(())
}
