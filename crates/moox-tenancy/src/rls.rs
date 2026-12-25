use laravel::db::{self, AssertSqlSafe};

use crate::id::TenantId;
use crate::tables;

const RLS_LOCK: i64 = 87236401;

pub async fn refuse_bypass_role() -> laravel::Result<()> {
    let row =
        db::query!("SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = current_user")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("database role is missing"))?;
    let superuser: bool = row.try_get("rolsuper")?;
    let bypass: bool = row.try_get("rolbypassrls")?;
    if superuser || bypass {
        return Err(laravel::Error::msg(
            "shared tenancy refuses to start when the app role can bypass RLS",
        ));
    }
    Ok(())
}

pub async fn apply(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    db::query!("SELECT set_config('app.current_tenant', {tenant}, true)")
        .select_one()
        .await?;
    Ok(())
}

pub async fn reset() -> laravel::Result<()> {
    db::query!("SELECT set_config('app.current_tenant', '', true)")
        .select_one()
        .await?;
    Ok(())
}

pub async fn schema_ready() -> laravel::Result<bool> {
    for table in tables::registered_tables() {
        if db::default_connection()?.schema().has_table(&table).await?
            && !has_tenant_column(&table).await?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn ready_to_serve() -> laravel::Result<bool> {
    if !schema_ready().await? {
        return Ok(false);
    }
    if !crate::install::complete().await? {
        return Ok(false);
    }
    if crate::config::settings().mode()? != crate::config::Mode::Shared {
        return Ok(true);
    }
    for table in tables::registered_tables() {
        if db::default_connection()?.schema().has_table(&table).await?
            && !force_rls_enabled(&table).await?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn protect_registered() -> laravel::Result<()> {
    laravel::db::transaction(async |_tx| {
        let lock = RLS_LOCK;
        db::query!("SELECT pg_advisory_xact_lock({lock})")
            .select_one()
            .await?;
        for table in tables::registered_tables() {
            protect(&table).await?;
        }
        Ok(())
    })
    .await
}

pub async fn protect(table: &str) -> laravel::Result<()> {
    if !db::default_connection()?.schema().has_table(table).await? {
        return Ok(());
    }
    if !has_tenant_column(table).await? {
        return Err(laravel::Error::msg(format!(
            "registered tenant table {table} has no tenant_id column"
        )));
    }
    let ident = quote_ident(table)?;
    db::default_connection()?
        .query(AssertSqlSafe(format!(
            "ALTER TABLE {ident} ENABLE ROW LEVEL SECURITY"
        )))
        .statement()
        .await?;
    db::default_connection()?
        .query(AssertSqlSafe(format!(
            "ALTER TABLE {ident} FORCE ROW LEVEL SECURITY"
        )))
        .statement()
        .await?;
    db::default_connection()?
        .query(AssertSqlSafe(format!(
            "DROP POLICY IF EXISTS moox_tenancy_isolation ON {ident}"
        )))
        .statement()
        .await?;
    let predicate = if table == "users" {
        "(super_admin = true AND tenant_id IS NULL AND coalesce(nullif(current_setting('app.current_tenant', true), ''), '') = '') OR (tenant_id = current_setting('app.current_tenant', true))"
    } else {
        "tenant_id = current_setting('app.current_tenant', true)"
    };
    db::default_connection()?
        .query(AssertSqlSafe(format!(
            "CREATE POLICY moox_tenancy_isolation ON {ident} USING ({predicate}) WITH CHECK ({predicate})"
        )))
        .statement()
        .await?;
    Ok(())
}

async fn force_rls_enabled(table: &str) -> laravel::Result<bool> {
    let table = table.to_owned();
    let row = db::query!(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = {table} AND relnamespace = 'public'::regnamespace"
    )
    .select_one()
    .await?;
    let Some(row) = row else {
        return Ok(false);
    };
    let enabled: bool = row.try_get("relrowsecurity")?;
    let forced: bool = row.try_get("relforcerowsecurity")?;
    Ok(enabled && forced)
}

async fn has_tenant_column(table: &str) -> laravel::Result<bool> {
    let table = table.to_owned();
    let row = db::query!(
        "SELECT 1 AS present FROM information_schema.columns WHERE table_schema = 'public' AND table_name = {table} AND column_name = 'tenant_id'"
    )
    .select_one()
    .await?;
    Ok(row.is_some())
}

fn quote_ident(name: &str) -> laravel::Result<String> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(laravel::Error::msg("table name is invalid"));
    }
    Ok(format!("\"{name}\""))
}
