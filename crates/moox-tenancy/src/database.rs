use std::future::Future;

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, AssertSqlSafe};

use crate::id::TenantId;

const CENTRAL: &str = "moox_tenancy_central";

pub fn central_name() -> &'static str {
    CENTRAL
}

pub async fn prepare_central() -> laravel::Result<()> {
    let manager = db::manager();
    let current = manager.default_connection_name();
    let config = manager.configuration(&current)?;
    manager.add_connection(CENTRAL, config);
    Ok(())
}

pub async fn on_central<T>(work: impl Future<Output = laravel::Result<T>>) -> laravel::Result<T> {
    if crate::config::settings().mode()? == crate::config::Mode::Database {
        db::using_connection(CENTRAL, work).await
    } else {
        work.await
    }
}

pub async fn register_tenant_connection(id: &TenantId) -> laravel::Result<()> {
    let manager = db::manager();
    let mut config = manager.configuration(CENTRAL)?;
    config.source = rewrite_database(&config, &id.database_name())?;
    manager.add_connection(connection_name(id), config);
    Ok(())
}

pub async fn provision(id: &TenantId) -> laravel::Result<()> {
    let created = create_database(id).await?;
    register_tenant_connection(id).await?;
    let migrated = db::using_connection(connection_name(id), migrate_tenant()).await;
    if let Err(error) = migrated {
        if created {
            drop_tenant(id).await?;
        }
        return Err(error);
    }
    mark_owner(id).await
}

pub async fn drop_tenant(id: &TenantId) -> laravel::Result<()> {
    if !database_exists(id).await? {
        return Ok(());
    }
    if !owns_database(id).await? {
        return Err(laravel::Error::msg(
            "tenant database is not owned by this installation",
        ));
    }
    let name = id.database_name();
    db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{name}' AND pid <> pg_backend_pid()"
        )))
        .select()
        .await?;
    db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!("DROP DATABASE IF EXISTS \"{name}\"")))
        .unprepared()
        .await?;
    Ok(())
}

async fn migrate_tenant() -> laravel::Result<()> {
    db::migrate().await?;
    Ok(())
}

async fn create_database(id: &TenantId) -> laravel::Result<bool> {
    if database_exists(id).await? {
        if owns_database(id).await? {
            return Ok(false);
        }
        return Err(laravel::Error::msg(
            "tenant database already exists and is not owned by this installation",
        ));
    }
    let name = id.database_name();
    db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .unprepared()
        .await?;
    Ok(true)
}

async fn database_exists(id: &TenantId) -> laravel::Result<bool> {
    let name = id.database_name();
    let exists = db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!(
            "SELECT 1 AS present FROM pg_database WHERE datname = '{name}'"
        )))
        .select_one()
        .await?;
    Ok(exists.is_some())
}

async fn owns_database(id: &TenantId) -> laravel::Result<bool> {
    register_tenant_connection(id).await?;
    let tenant = id.as_str().to_owned();
    db::using_connection(connection_name(id), async {
        if !db::default_connection()?
            .schema()
            .has_table("moox_tenancy_owner")
            .await?
        {
            return Ok(false);
        }
        let row = db::query!("SELECT tenant_id FROM moox_tenancy_owner WHERE tenant_id = {tenant}")
            .select_one()
            .await?;
        Ok(row.is_some())
    })
    .await
}

async fn mark_owner(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    db::using_connection(connection_name(id), async {
        db::query!("CREATE TABLE IF NOT EXISTS moox_tenancy_owner (tenant_id TEXT PRIMARY KEY)")
            .statement()
            .await?;
        db::query!(
            "INSERT INTO moox_tenancy_owner (tenant_id) VALUES ({tenant}) ON CONFLICT (tenant_id) DO NOTHING"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}

pub fn connection_name(id: &TenantId) -> String {
    format!("tenant_{}", id.as_str().replace('-', "_"))
}

fn rewrite_database(
    config: &ConnectionConfig,
    database: &str,
) -> laravel::Result<laravel::config::database::Source> {
    let laravel::config::database::Source::Url(url) = &config.source else {
        return Err(laravel::Error::msg("tenancy needs a database URL"));
    };
    let rewritten = replace_database(url, database)?;
    Ok(laravel::config::database::Source::Url(rewritten))
}

fn replace_database(url: &str, database: &str) -> laravel::Result<String> {
    let (base, query) = url.split_once('?').unwrap_or((url, ""));
    let slash = base
        .rfind('/')
        .ok_or_else(|| laravel::Error::msg("database URL has no database name"))?;
    let mut rewritten = format!("{}/{database}", &base[..slash]);
    if !query.is_empty() {
        rewritten.push('?');
        rewritten.push_str(query);
    }
    Ok(rewritten)
}
