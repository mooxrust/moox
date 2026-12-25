use std::future::Future;

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, AssertSqlSafe};

use crate::id::TenantId;

const CENTRAL: &str = "moox_tenancy_central";

pub fn central_name() -> &'static str {
    CENTRAL
}

pub fn configure_central(config: &mut laravel::config::Config) {
    let default = config.database.default.clone();
    if default == CENTRAL {
        return;
    }
    if let Some(connection) = config.database.connections.get(&default).cloned() {
        config
            .database
            .connections
            .insert(CENTRAL.to_owned(), connection);
        config.database.default = CENTRAL.to_owned();
    }
}

pub async fn prepare_central() -> laravel::Result<()> {
    let manager = db::manager();
    if !manager
        .connection_names()
        .iter()
        .any(|name| name == CENTRAL)
    {
        let current = manager.default_connection_name();
        let config = manager.configuration(&current)?;
        manager.add_connection(CENTRAL, config);
    }
    manager.set_default_connection(CENTRAL);
    ensure_installation().await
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

pub async fn use_tenant_connection(id: &TenantId) -> laravel::Result<()> {
    Box::pin(use_tenant_connection_inner(id)).await
}

async fn use_tenant_connection_inner(id: &TenantId) -> laravel::Result<()> {
    register_tenant_connection(id).await?;
    if owns_database(id).await? {
        Ok(())
    } else {
        Err(laravel::Error::msg(
            "tenant database is not owned by this installation",
        ))
    }
}

pub async fn provision(id: &TenantId) -> laravel::Result<()> {
    let created = create_database(id).await?;
    register_tenant_connection(id).await?;
    if let Err(error) = mark_owner(id).await {
        if created {
            let _ = drop_created_database(id).await;
        }
        return Err(error);
    }
    let migrated = db::using_connection(connection_name(id), migrate_tenant()).await;
    if let Err(error) = migrated {
        if created {
            let _ = drop_tenant(id).await;
        }
        return Err(error);
    }
    clear_provisioning(id).await?;
    Ok(())
}

pub async fn drop_tenant(id: &TenantId) -> laravel::Result<()> {
    if !database_exists(id).await? {
        clear_provisioning(id).await?;
        return Ok(());
    }
    if !owns_database(id).await? {
        if provisioning_recorded(id).await?
            && empty_unmarked_database(id).await?
            && database_owned_by_current_role(id).await?
        {
            drop_created_database(id).await?;
            return Ok(());
        }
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
    clear_provisioning(id).await?;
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
        if provisioning_recorded_inner(id).await?
            && empty_unmarked_database(id).await?
            && database_owned_by_current_role(id).await?
        {
            return Ok(false);
        }
        return Err(laravel::Error::msg(
            "tenant database already exists and is not owned by this installation",
        ));
    }
    record_provisioning(id).await?;
    let name = id.database_name();
    db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .unprepared()
        .await?;
    Ok(true)
}

async fn drop_created_database(id: &TenantId) -> laravel::Result<()> {
    if !database_exists(id).await? {
        return Ok(());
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
    clear_provisioning(id).await?;
    Ok(())
}

async fn database_owned_by_current_role(id: &TenantId) -> laravel::Result<bool> {
    let name = id.database_name();
    let row = db::connection(CENTRAL)?
        .query(AssertSqlSafe(format!(
            "SELECT 1 AS present FROM pg_database d JOIN pg_roles r ON r.oid = d.datdba WHERE d.datname = '{name}' AND r.rolname = current_user"
        )))
        .select_one()
        .await?;
    Ok(row.is_some())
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
    Box::pin(owns_database_inner(id)).await
}

async fn owns_database_inner(id: &TenantId) -> laravel::Result<bool> {
    register_tenant_connection(id).await?;
    let tenant = id.as_str().to_owned();
    let installation = installation_id().await?;
    db::using_connection(connection_name(id), async {
        if !db::default_connection()?
            .schema()
            .has_table("moox_tenancy_owner")
            .await?
        {
            return Ok(false);
        }
        if !has_installation_column().await? {
            return Ok(false);
        }
        let row = db::query!(
            "SELECT tenant_id FROM moox_tenancy_owner WHERE tenant_id = {tenant} AND installation_id = {installation}"
        )
        .select_one()
        .await?;
        Ok(row.is_some())
    })
    .await
}

async fn empty_unmarked_database(id: &TenantId) -> laravel::Result<bool> {
    register_tenant_connection(id).await?;
    match db::using_connection(connection_name(id), async {
        if db::default_connection()?
            .schema()
            .has_table("moox_tenancy_owner")
            .await?
        {
            return Ok::<bool, laravel::Error>(false);
        }
        let row = db::query!(
            "SELECT COUNT(*) AS total FROM (
                SELECT c.oid
                FROM pg_catalog.pg_class c
                JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
                WHERE n.nspname <> 'pg_catalog'
                  AND n.nspname <> 'information_schema'
                  AND n.nspname NOT LIKE 'pg_toast%'
                  AND n.nspname NOT LIKE 'pg_temp%'
                UNION ALL
                SELECT p.oid
                FROM pg_catalog.pg_proc p
                JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace
                WHERE n.nspname <> 'pg_catalog'
                  AND n.nspname <> 'information_schema'
                  AND n.nspname NOT LIKE 'pg_toast%'
                  AND n.nspname NOT LIKE 'pg_temp%'
                UNION ALL
                SELECT t.oid
                FROM pg_catalog.pg_type t
                JOIN pg_catalog.pg_namespace n ON n.oid = t.typnamespace
                WHERE n.nspname <> 'pg_catalog'
                  AND n.nspname <> 'information_schema'
                  AND n.nspname NOT LIKE 'pg_toast%'
                  AND n.nspname NOT LIKE 'pg_temp%'
                UNION ALL
                SELECT n.oid
                FROM pg_catalog.pg_namespace n
                WHERE n.nspname <> 'pg_catalog'
                  AND n.nspname <> 'information_schema'
                  AND n.nspname <> 'public'
                  AND n.nspname NOT LIKE 'pg_toast%'
                  AND n.nspname NOT LIKE 'pg_temp%'
                UNION ALL
                SELECT oid FROM pg_catalog.pg_largeobject_metadata
                UNION ALL
                SELECT oid FROM pg_catalog.pg_extension WHERE extname <> 'plpgsql'
                UNION ALL
                SELECT oid FROM pg_catalog.pg_event_trigger
                UNION ALL
                SELECT oid FROM pg_catalog.pg_foreign_data_wrapper
                UNION ALL
                SELECT oid FROM pg_catalog.pg_publication
            ) objects"
        )
        .select_one()
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant database object list is missing"))?;
        let total: i64 = row.try_get("total")?;
        Ok(total == 0)
    })
    .await
    {
        Ok(empty) => Ok(empty),
        Err(_) => Ok(false),
    }
}

async fn mark_owner(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    let installation = installation_id().await?;
    db::using_connection(connection_name(id), async {
        db::query!(
            "CREATE TABLE IF NOT EXISTS moox_tenancy_owner (tenant_id TEXT PRIMARY KEY, installation_id TEXT NOT NULL)"
        )
        .statement()
        .await?;
        db::query!(
            "ALTER TABLE moox_tenancy_owner ADD COLUMN IF NOT EXISTS installation_id TEXT"
        )
        .statement()
        .await?;
        db::query!(
            "INSERT INTO moox_tenancy_owner (tenant_id, installation_id) VALUES ({tenant}, {installation}) ON CONFLICT (tenant_id) DO NOTHING"
        )
        .statement()
        .await?;
        let row = db::query!(
            "SELECT installation_id FROM moox_tenancy_owner WHERE tenant_id = {tenant}"
        )
        .select_one()
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant database owner marker is missing"))?;
        let marked: String = row.try_get("installation_id")?;
        if marked != installation {
            return Err(laravel::Error::msg(
                "tenant database is not owned by this installation",
            ));
        }
        Ok(())
    })
    .await
}

async fn ensure_installation() -> laravel::Result<()> {
    Box::pin(ensure_installation_inner()).await
}

async fn ensure_installation_inner() -> laravel::Result<()> {
    on_central(async {
        laravel::db::transaction(async |_tx| {
            let lock = 87236402;
            db::query!("SELECT pg_advisory_xact_lock({lock})")
                .select_one()
                .await?;
            db::query!("CREATE TABLE IF NOT EXISTS moox_tenancy_installation (id TEXT PRIMARY KEY)")
                .statement()
                .await?;
            db::query!(
                "CREATE TABLE IF NOT EXISTS moox_tenancy_provisioning (tenant_id TEXT PRIMARY KEY, installation_id TEXT NOT NULL)"
            )
            .statement()
            .await?;
            db::query!(
                "DELETE FROM moox_tenancy_installation WHERE id <> (SELECT id FROM moox_tenancy_installation ORDER BY id LIMIT 1)"
            )
            .statement()
            .await?;
            let existing = db::query!("SELECT id FROM moox_tenancy_installation LIMIT 1")
                .select_one()
                .await?;
            if existing.is_some() {
                return Ok(());
            }
            let id = laravel::str::random(32);
            db::query!("INSERT INTO moox_tenancy_installation (id) VALUES ({id})")
                .statement()
                .await?;
            Ok(())
        })
        .await
    })
    .await
}

async fn installation_id() -> laravel::Result<String> {
    on_central(async {
        let row = db::query!("SELECT id FROM moox_tenancy_installation LIMIT 1")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("tenancy installation id is missing"))?;
        row.try_get("id")
    })
    .await
}

pub async fn provisioning_recorded(id: &TenantId) -> laravel::Result<bool> {
    provisioning_recorded_inner(id).await
}

async fn record_provisioning(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    let installation = installation_id().await?;
    on_central(async {
        db::query!(
            "INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ({tenant}, {installation}) ON CONFLICT (tenant_id) DO UPDATE SET installation_id = EXCLUDED.installation_id"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}

async fn provisioning_recorded_inner(id: &TenantId) -> laravel::Result<bool> {
    let tenant = id.as_str().to_owned();
    let installation = installation_id().await?;
    on_central(async {
        let row = db::query!(
            "SELECT tenant_id FROM moox_tenancy_provisioning WHERE tenant_id = {tenant} AND installation_id = {installation}"
        )
        .select_one()
        .await?;
        Ok(row.is_some())
    })
    .await
}

async fn clear_provisioning(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    on_central(async {
        db::query!("DELETE FROM moox_tenancy_provisioning WHERE tenant_id = {tenant}")
            .statement()
            .await?;
        Ok(())
    })
    .await
}

async fn has_installation_column() -> laravel::Result<bool> {
    let row = db::query!(
        "SELECT 1 AS present FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'moox_tenancy_owner' AND column_name = 'installation_id'"
    )
    .select_one()
    .await?;
    Ok(row.is_some())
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
