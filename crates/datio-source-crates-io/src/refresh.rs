use laravel::{Error, Result, db};
use serde::Deserialize;
use serde_json::Value;

use crate::{api::Api, jobs::Version};

#[derive(Deserialize)]
struct CrateDetails {
    #[serde(rename = "crate")]
    krate: Value,
    versions: Vec<Value>,
    categories: Vec<Value>,
    keywords: Vec<Value>,
}

#[derive(Deserialize)]
struct Owners {
    users: Vec<Value>,
}

#[derive(Deserialize)]
struct Downloads {
    version_downloads: Vec<Value>,
}

#[derive(Deserialize)]
struct Dependencies {
    dependencies: Vec<Value>,
}

#[derive(Deserialize)]
struct Summary {
    num_downloads: i64,
}

#[derive(Deserialize)]
struct Categories {
    categories: Vec<Value>,
    meta: CategoryTotal,
}

#[derive(Deserialize)]
struct CategoryTotal {
    total: usize,
}

pub(crate) async fn krate(api: &Api, name: &str) -> Result<()> {
    let path = crate_path(name)?;
    let Some(details): Option<CrateDetails> = api.find(&path).await? else {
        let now = laravel::now().timestamp();
        db::query!(
            "UPDATE crates_io.crates SET removed_at = coalesce(removed_at, {now})
                   WHERE lower(replace(name, '-', '_')) = lower(replace({name}, '-', '_'))"
        )
        .statement()
        .await?;
        return Ok(());
    };
    let owners: Owners = api.get(&format!("{path}/owners")).await?;
    let downloads: Downloads = api.get(&format!("{path}/downloads")).await?;

    db::transaction(async |_| {
        let crate_id = store_crate(&details.krate).await?;
        let versions = Value::Array(details.versions);
        store_versions(crate_id, &versions).await?;
        store_default_version(crate_id, &details.krate).await?;
        store_taxonomy(
            crate_id,
            Value::Array(details.categories),
            Value::Array(details.keywords),
        )
        .await?;
        store_owners(crate_id, Value::Array(owners.users)).await?;
        store_downloads(Value::Array(downloads.version_downloads)).await?;
        Ok(())
    })
    .await
}

pub(crate) async fn version(api: &Api, version: &Version) -> Result<()> {
    let path = crate_path(&version.name)?;
    let num = &version.num;
    if num.is_empty()
        || !num
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-+".contains(&byte))
    {
        return Err(Error::msg("Invalid crates.io version number"));
    }
    let path = format!("{path}/{num}");
    let version_id = version.id;
    if version.pending_details
        && laravel::config().app.env != laravel::config::app::Environment::Testing
    {
        let _ = crate::index::apply_sparse(&version.name).await?;
    }
    let dependencies = if version.pending_details {
        match api
            .find::<Dependencies>(&format!("{path}/dependencies"))
            .await?
        {
            Some(deps) => {
                if deps
                    .dependencies
                    .iter()
                    .any(|row| row["version_id"].as_i64() != Some(i64::from(version_id)))
                {
                    return Err(Error::msg(
                        "crates.io returned dependencies for a different version",
                    ));
                }
                Some(Value::Array(deps.dependencies))
            }
            None => None,
        }
    } else {
        None
    };
    let Some(downloads): Option<Downloads> = api.find(&format!("{path}/downloads")).await? else {
        return mark_version_checked(version_id).await;
    };
    if downloads
        .version_downloads
        .iter()
        .any(|row| row["version"].as_i64() != Some(i64::from(version_id)))
    {
        return Err(Error::msg(
            "crates.io returned downloads for a different version",
        ));
    }

    db::transaction(async |_| {
        if let Some(deps) = dependencies {
            store_dependencies(version_id, deps).await?;
            mark_version_checked(version_id).await?;
        }
        store_downloads(Value::Array(downloads.version_downloads)).await
    })
    .await
}

pub(crate) async fn registry(api: &Api) -> Result<()> {
    let summary: Summary = api.get("/summary").await?;
    let mut page = 1;
    let mut categories = Vec::new();
    loop {
        let response: Categories = api
            .get(&format!("/categories?per_page=100&page={page}"))
            .await?;
        let empty = response.categories.is_empty();
        categories.extend(response.categories);
        if categories.len() >= response.meta.total {
            break;
        }
        if empty {
            return Err(Error::msg(
                "crates.io returned an incomplete category catalog",
            ));
        }
        page += 1;
    }
    db::transaction(async |_| {
        let total = summary.num_downloads;
        db::query!("DELETE FROM crates_io.metadata")
            .statement()
            .await?;
        db::query!("INSERT INTO crates_io.metadata (total_downloads) VALUES ({total})")
            .statement()
            .await?;
        store_categories(&Value::Array(categories)).await
    })
    .await
}

fn crate_path(name: &str) -> Result<String> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    {
        return Err(Error::msg("Invalid crates.io crate name"));
    }
    Ok(format!("/crates/{name}"))
}

async fn store_crate(krate: &Value) -> Result<i32> {
    let row = db::query!(
        "INSERT INTO crates_io.crates (id, name, created_at, updated_at, description, homepage, documentation, repository, trustpub_only)
         SELECT coalesce(c.id, nextval('crates_io.local_id')), r.name, r.created_at, r.updated_at, r.description,
                r.homepage, r.documentation, r.repository, coalesce(r.trustpub_only,false)
         FROM jsonb_to_record({krate}::jsonb) AS r(name text, created_at timestamptz, updated_at timestamptz,
              description text, homepage text, documentation text, repository text, trustpub_only boolean)
         LEFT JOIN crates_io.crates c ON lower(replace(c.name, '-', '_')) = lower(replace(r.name, '-', '_'))
         ON CONFLICT ((lower(replace(name, '-', '_')))) DO UPDATE SET name=excluded.name, updated_at=excluded.updated_at,
              description=excluded.description, homepage=excluded.homepage, documentation=excluded.documentation,
              repository=excluded.repository, trustpub_only=excluded.trustpub_only, removed_at=NULL
         RETURNING id, lower(replace(name, '-', '_')) AS canonical"
    ).insert_returning().await?.ok_or_else(|| Error::msg("Could not save crates.io crate"))?;
    let id: i32 = row.try_get("id")?;
    let canonical: String = row.try_get("canonical")?;
    db::query!("UPDATE crates_io.dependencies SET crate_id={id} WHERE target_name={canonical} AND crate_id IS NULL")
        .statement()
        .await?;
    db::query!(
        "INSERT INTO crates_io.crate_downloads (crate_id, downloads) VALUES ({id}, ({krate}::jsonb->>'downloads')::bigint)
         ON CONFLICT (crate_id) DO UPDATE SET downloads=excluded.downloads"
    ).statement().await?;
    Ok(id)
}

async fn store_versions(crate_id: i32, versions: &Value) -> Result<()> {
    db::query!(
        "INSERT INTO crates_io.users (id, name, username, created_at)
         SELECT DISTINCT ON (id) id, name, login, created_at
         FROM jsonb_to_recordset({versions}::jsonb) v(published_by jsonb)
         CROSS JOIN LATERAL jsonb_to_record(CASE WHEN jsonb_typeof(v.published_by)='object' THEN v.published_by ELSE '{{}}'::jsonb END)
           p(id integer, name text, login text, created_at timestamptz)
         WHERE id IS NOT NULL
         ON CONFLICT (id) DO UPDATE SET name=excluded.name,username=excluded.username,
            created_at=coalesce(excluded.created_at,users.created_at)"
    ).statement().await?;
    db::query!(
        "INSERT INTO crates_io.versions (id, crate_id, num, num_no_build, updated_at, created_at, downloads,
           features, yanked, license, crate_size, published_by, links, rust_version, has_lib, bin_names,
           edition, description, homepage, documentation, repository, categories, keywords, tar_sha256, pending_details)
         SELECT v.id, {crate_id}, v.num, split_part(v.num,'+',1), v.updated_at, v.created_at, v.downloads, v.features,
           v.yanked, v.license, coalesce(v.crate_size,0), (v.published_by->>'id')::integer, v.lib_links, v.rust_version,
           v.has_lib, v.bin_names, v.edition, v.description, v.homepage, v.documentation, v.repository,
           coalesce(v.categories,ARRAY[]::text[]), coalesce(v.keywords,ARRAY[]::text[]), decode(v.checksum,'hex'), true
         FROM jsonb_to_recordset({versions}::jsonb) v(id integer, num text, updated_at timestamptz, created_at timestamptz,
           downloads integer, features jsonb, yanked boolean, license text, crate_size integer, published_by jsonb,
           lib_links text, rust_version text, has_lib boolean, bin_names text[], edition text, description text, homepage text,
           documentation text, repository text, categories text[], keywords text[], checksum text)
         ON CONFLICT (id) DO UPDATE SET updated_at=excluded.updated_at, downloads=excluded.downloads, yanked=excluded.yanked,
           license=excluded.license, features=excluded.features, published_by=coalesce(excluded.published_by,versions.published_by),
           links=excluded.links, rust_version=excluded.rust_version, has_lib=excluded.has_lib,
           bin_names=excluded.bin_names, edition=excluded.edition, description=excluded.description,
           homepage=excluded.homepage, documentation=excluded.documentation, repository=excluded.repository,
           pending_details=versions.pending_details OR versions.updated_at IS DISTINCT FROM excluded.updated_at"
    ).statement().await?;
    Ok(())
}

async fn store_default_version(crate_id: i32, krate: &Value) -> Result<()> {
    db::query!(
        "INSERT INTO crates_io.default_versions (crate_id, version_id, num_versions)
         SELECT {crate_id}, id, ({krate}::jsonb->>'num_versions')::integer
         FROM crates_io.versions WHERE crate_id={crate_id} AND num=({krate}::jsonb->>'default_version')
         ON CONFLICT (crate_id) DO UPDATE SET version_id=excluded.version_id, num_versions=excluded.num_versions"
    )
    .statement()
    .await?;
    Ok(())
}

async fn store_taxonomy(crate_id: i32, categories: Value, keywords: Value) -> Result<()> {
    store_categories(&categories).await?;
    db::query!(
        "INSERT INTO crates_io.keywords (id, keyword, crates_cnt, created_at)
         SELECT coalesce(k.id,nextval('crates_io.local_id')), r.keyword, r.crates_cnt, r.created_at
         FROM jsonb_to_recordset({keywords}::jsonb) r(keyword text, crates_cnt integer, created_at timestamptz)
         LEFT JOIN crates_io.keywords k ON k.keyword=r.keyword
         ON CONFLICT (keyword) DO UPDATE SET crates_cnt=excluded.crates_cnt"
    )
    .statement()
    .await?;
    db::query!("DELETE FROM crates_io.crates_categories WHERE crate_id={crate_id}")
        .statement()
        .await?;
    db::query!(
        "INSERT INTO crates_io.crates_categories (crate_id, category_id)
         SELECT {crate_id}, id FROM crates_io.categories
         WHERE slug IN (SELECT row->>'slug' FROM jsonb_array_elements({categories}::jsonb) row)"
    )
    .statement()
    .await?;
    db::query!("DELETE FROM crates_io.crates_keywords WHERE crate_id={crate_id}")
        .statement()
        .await?;
    db::query!(
        "INSERT INTO crates_io.crates_keywords (crate_id, keyword_id)
         SELECT {crate_id}, id FROM crates_io.keywords
         WHERE keyword IN (SELECT row->>'keyword' FROM jsonb_array_elements({keywords}::jsonb) row)"
    )
    .statement()
    .await?;
    Ok(())
}

async fn store_categories(categories: &Value) -> Result<()> {
    db::query!(
        "INSERT INTO crates_io.categories (id, category, slug, description, crates_cnt, created_at)
         SELECT coalesce(c.id,nextval('crates_io.local_id')), r.category, r.slug, r.description, r.crates_cnt, r.created_at
         FROM jsonb_to_recordset({categories}::jsonb) r(category text, slug text, description text, crates_cnt integer, created_at timestamptz)
         LEFT JOIN crates_io.categories c ON c.slug=r.slug
         ON CONFLICT (slug) DO UPDATE SET category=excluded.category, description=excluded.description, crates_cnt=excluded.crates_cnt"
    ).statement().await?;
    Ok(())
}

async fn store_owners(crate_id: i32, owners: Value) -> Result<()> {
    db::query!(
        "INSERT INTO crates_io.users (id,name,username)
         SELECT id,name,login FROM jsonb_to_recordset({owners}::jsonb) o(id integer, name text, login text, kind text)
         WHERE kind='user' ON CONFLICT (id) DO UPDATE SET name=excluded.name, username=excluded.username"
    )
    .statement()
    .await?;
    db::query!(
        "INSERT INTO crates_io.teams (id,name,login,avatar)
         SELECT id,name,login,avatar FROM jsonb_to_recordset({owners}::jsonb) o(id integer, name text, login text, avatar text, kind text)
         WHERE kind='team' ON CONFLICT (id) DO UPDATE SET name=excluded.name, login=excluded.login, avatar=excluded.avatar"
    ).statement().await?;
    db::query!(
        "WITH current_owners AS (
           SELECT id, CASE kind WHEN 'user' THEN 0 WHEN 'team' THEN 1 END AS kind
           FROM jsonb_to_recordset({owners}::jsonb) o(id integer, kind text)
         ), removed AS (
           DELETE FROM crates_io.crate_owners o WHERE crate_id={crate_id}
             AND NOT EXISTS (SELECT 1 FROM current_owners c WHERE c.id=o.owner_id AND c.kind=o.owner_kind)
         )
         INSERT INTO crates_io.crate_owners (crate_id,owner_id,owner_kind)
         SELECT {crate_id},id,kind FROM current_owners ON CONFLICT DO NOTHING"
    )
    .statement()
    .await?;
    Ok(())
}

pub(crate) async fn store_index_dependencies(version_id: i32, deps: Value) -> Result<()> {
    store_dependencies(version_id, deps).await
}

async fn store_dependencies(version_id: i32, deps: Value) -> Result<()> {
    db::query!("DELETE FROM crates_io.dependencies WHERE version_id={version_id}")
        .statement()
        .await?;
    db::query!(
        "INSERT INTO crates_io.dependencies (id, version_id, crate_id, target_name, req, optional,
           default_features, features, target, kind, explicit_name)
         SELECT r.id, {version_id}, c.id, lower(replace(r.crate_id,'-','_')), r.req, r.optional, r.default_features,
           r.features, r.target, CASE r.kind WHEN 'normal' THEN 0 WHEN 'build' THEN 1 WHEN 'dev' THEN 2 END, r.explicit_name
         FROM jsonb_to_recordset({deps}::jsonb) r(id integer, crate_id text, req text, optional boolean,
           default_features boolean, features text[], target text, kind text, explicit_name text)
         LEFT JOIN crates_io.crates c ON lower(replace(c.name,'-','_'))=lower(replace(r.crate_id,'-','_'))"
    ).statement().await?;
    Ok(())
}

async fn store_downloads(downloads: Value) -> Result<()> {
    db::query!(
        "INSERT INTO crates_io.version_downloads (version_id, date, downloads)
         SELECT version, date, downloads
         FROM jsonb_to_recordset({downloads}::jsonb) r(version integer, date date, downloads integer)
         WHERE NOT EXISTS (SELECT 1 FROM crates_io.sync_state WHERE name='download-archive'
                           AND r.date <= (through_at AT TIME ZONE 'UTC')::date)
         ON CONFLICT (version_id, date) DO UPDATE SET downloads=excluded.downloads"
    )
    .statement()
    .await?;
    Ok(())
}

async fn mark_version_checked(version_id: i32) -> Result<()> {
    db::query!("UPDATE crates_io.versions SET pending_details=false WHERE id={version_id}")
        .statement()
        .await?;
    Ok(())
}
