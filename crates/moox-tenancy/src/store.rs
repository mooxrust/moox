use laravel::db::{self, Values, col};

use crate::config::{Mode, settings};
use crate::database;
use crate::id::TenantId;
use crate::rls;
use crate::tables;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tenant {
    pub id: TenantId,
    pub name: String,
    pub down: bool,
}

pub async fn find_active(id: &TenantId) -> laravel::Result<Tenant> {
    find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant does not exist"))
}

pub async fn find(id: &TenantId) -> laravel::Result<Option<Tenant>> {
    let id = id.as_str().to_owned();
    database::on_central(async {
        let row = db::query!("SELECT id, name, down FROM moox_tenancy_tenants WHERE id = {id}")
            .select_one()
            .await?;
        row.map(tenant_from_row).transpose()
    })
    .await
}

pub async fn find_by_host(host: &str) -> laravel::Result<Option<Tenant>> {
    let host = host.trim().to_ascii_lowercase();
    database::on_central(async {
        let row = db::query!("SELECT tenant_id FROM moox_tenancy_domains WHERE host = {host}")
            .select_one()
            .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let tenant_id: String = row.try_get("tenant_id")?;
        find(&TenantId::parse(tenant_id)?).await
    })
    .await
}

pub async fn host_for(id: &TenantId) -> laravel::Result<String> {
    let tenant_id = id.as_str().to_owned();
    database::on_central(async {
        let row = db::query!("SELECT host FROM moox_tenancy_domains WHERE tenant_id = {tenant_id}")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("tenant host is missing"))?;
        row.try_get("host")
    })
    .await
}

pub async fn list_tenants() -> laravel::Result<Vec<Tenant>> {
    database::on_central(async {
        let rows = db::query!("SELECT id, name, down FROM moox_tenancy_tenants ORDER BY id")
            .select()
            .await?;
        rows.into_iter().map(tenant_from_row).collect()
    })
    .await
}

pub async fn create_tenant(id: TenantId, name: &str, host: &str) -> laravel::Result<Tenant> {
    let host = normalize_host(host)?;
    if let Some(existing) = find(&id).await? {
        if resume_incomplete(&id, &existing, &host).await? {
            return finish_provision(id, existing.name, false).await;
        }
        return Err(laravel::Error::msg("tenant already exists"));
    }
    database::on_central(async {
        laravel::db::transaction(async |_tx| {
            db::table("moox_tenancy_tenants")
                .insert(
                    Values::new()
                        .set("id", id.as_str())
                        .set("name", name)
                        .set("down", true),
                )
                .await?;
            db::table("moox_tenancy_domains")
                .insert(
                    Values::new()
                        .set("host", host.as_str())
                        .set("tenant_id", id.as_str()),
                )
                .await?;
            Ok(())
        })
        .await
    })
    .await?;
    finish_provision(id, name.to_owned(), true).await
}

async fn resume_incomplete(id: &TenantId, existing: &Tenant, host: &str) -> laravel::Result<bool> {
    if !existing.down || settings().mode()? != Mode::Database {
        return Ok(false);
    }
    if !database::provisioning_recorded(id).await? {
        return Ok(false);
    }
    Ok(host_for(id).await? == host)
}

async fn finish_provision(
    id: TenantId,
    name: String,
    abandon_on_error: bool,
) -> laravel::Result<Tenant> {
    let provisioned = match settings().mode()? {
        Mode::Shared => rls::protect_registered().await,
        Mode::Database => database::provision(&id).await,
    };
    if let Err(error) = provisioned {
        if abandon_on_error {
            let _ = abandon_incomplete(&id).await;
        }
        return Err(error);
    }
    set_tenant_down(&id, false).await?;
    Ok(Tenant {
        id,
        name,
        down: false,
    })
}

pub async fn set_tenant_down(id: &TenantId, down: bool) -> laravel::Result<()> {
    find_active_or_down(id).await?;
    database::on_central(async {
        db::table("moox_tenancy_tenants")
            .filter(col("id").eq(id.as_str()))
            .update(Values::new().set("down", down))
            .await?;
        Ok(())
    })
    .await
}

pub async fn delete_tenant(id: &TenantId) -> laravel::Result<()> {
    find_active_or_down(id).await?;
    set_tenant_down(id, true).await?;
    delete_queued_work(id).await?;
    delete_impersonation_tokens(id).await?;
    match settings().mode()? {
        Mode::Shared => {
            let previous = crate::context::snapshot();
            crate::context::enter_including_down(id.clone()).await?;
            let deleted = crate::context::bind_current(delete_shared_rows(id)).await;
            let restored = crate::context::restore(previous).await;
            deleted?;
            restored?;
        }
        Mode::Database => database::drop_tenant(id).await?,
    }
    database::on_central(async {
        db::table("moox_tenancy_domains")
            .filter(col("tenant_id").eq(id.as_str()))
            .delete()
            .await?;
        db::table("users")
            .filter(col("tenant_id").eq(id.as_str()))
            .delete()
            .await?;
        db::table("moox_tenancy_tenants")
            .filter(col("id").eq(id.as_str()))
            .delete()
            .await?;
        Ok(())
    })
    .await
}

async fn abandon_incomplete(id: &TenantId) -> laravel::Result<()> {
    database::on_central(async {
        db::table("moox_tenancy_domains")
            .filter(col("tenant_id").eq(id.as_str()))
            .delete()
            .await?;
        db::table("users")
            .filter(col("tenant_id").eq(id.as_str()))
            .delete()
            .await?;
        db::table("moox_tenancy_tenants")
            .filter(col("id").eq(id.as_str()))
            .delete()
            .await?;
        Ok(())
    })
    .await
}

async fn find_active_or_down(id: &TenantId) -> laravel::Result<Tenant> {
    find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant does not exist"))
}

async fn delete_shared_rows(id: &TenantId) -> laravel::Result<()> {
    for table in tables::registered_tables() {
        if db::default_connection()?.schema().has_table(&table).await? {
            db::table(table.as_str())
                .filter(col("tenant_id").eq(id.as_str()))
                .delete()
                .await?;
        }
    }
    Ok(())
}

async fn delete_impersonation_tokens(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    database::on_central(async {
        db::table("moox_tenancy_impersonation_tokens")
            .filter(col("tenant_id").eq(tenant.as_str()))
            .delete()
            .await?;
        Ok(())
    })
    .await
}

async fn delete_queued_work(id: &TenantId) -> laravel::Result<()> {
    let tenant = id.as_str().to_owned();
    database::on_central(async {
        delete_queued_rows("jobs", &tenant).await?;
        delete_queued_rows("failed_jobs", &tenant).await?;
        Ok(())
    })
    .await
}

async fn delete_queued_rows(table: &str, tenant: &str) -> laravel::Result<()> {
    if !db::default_connection()?.schema().has_table(table).await? {
        return Ok(());
    }
    let rows: Vec<(i64, String)> = db::table(table).select(["id", "payload"]).get().await?;
    for (id, payload) in rows {
        if payload_belongs_to_tenant(&payload, tenant) {
            db::table(table).filter(col("id").eq(id)).delete().await?;
        }
    }
    Ok(())
}

fn payload_belongs_to_tenant(payload: &str, tenant: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(payload) else {
        return false;
    };
    json_tenant(value.pointer("/data/tenant_id")) == Some(tenant)
        || json_tenant(value.pointer("/context/moox.tenancy.id")) == Some(tenant)
}

fn json_tenant(value: Option<&serde_json::Value>) -> Option<&str> {
    value.and_then(serde_json::Value::as_str)
}

fn tenant_from_row(row: laravel::db::Row) -> laravel::Result<Tenant> {
    Ok(Tenant {
        id: TenantId::parse(row.try_get::<String>("id")?)?,
        name: row.try_get("name")?,
        down: row.try_get("down")?,
    })
}

fn normalize_host(host: &str) -> laravel::Result<String> {
    let host = host.trim().to_ascii_lowercase();
    if host.is_empty() || host.contains('/') || host.contains(' ') {
        return Err(laravel::Error::msg("tenant host is invalid"));
    }
    Ok(host)
}
