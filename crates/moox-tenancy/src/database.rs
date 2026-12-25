use std::future::Future;

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, AssertSqlSafe};

use crate::config::{Mode, settings};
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
    if settings().mode()? == Mode::Database {
        db::using_connection(CENTRAL, work).await
    } else {
        work.await
    }
}

pub async fn enter_tenant(id: &TenantId) -> laravel::Result<()> {
    register_tenant_connection(id).await?;
    db::manager().set_default_connection(connection_name(id));
    Ok(())
}

pub async fn leave_tenant() -> laravel::Result<()> {
    db::manager().set_default_connection(CENTRAL);
    Ok(())
}

pub async fn provision(id: &TenantId) -> laravel::Result<()> {
    create_database(id).await?;
    register_tenant_connection(id).await?;
    db::using_connection(connection_name(id), migrate_tenant()).await
}

pub async fn drop_tenant(id: &TenantId) -> laravel::Result<()> {
    leave_tenant().await.ok();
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

async fn register_tenant_connection(id: &TenantId) -> laravel::Result<()> {
    let manager = db::manager();
    let mut config = manager.configuration(CENTRAL)?;
    config.source = rewrite_database(&config, &id.database_name())?;
    manager.add_connection(connection_name(id), config);
    Ok(())
}

async fn create_database(id: &TenantId) -> laravel::Result<()> {
    let name = id.database_name();
    let exists = db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!(
            "SELECT 1 AS present FROM pg_database WHERE datname = '{name}'"
        )))
        .select_one()
        .await?;
    if exists.is_some() {
        return Ok(());
    }
    db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .unprepared()
        .await?;
    Ok(())
}

fn connection_name(id: &TenantId) -> String {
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
