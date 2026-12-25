use laravel::db::{self, Values};

pub async fn record_central(
    action: &str,
    actor_id: i64,
    tenant_id: Option<&str>,
    detail: &str,
) -> laravel::Result<i64> {
    crate::database::on_central(async {
        db::table("moox_tenancy_audit")
            .insert(
                Values::new()
                    .set("action", action)
                    .set("actor_id", actor_id)
                    .set("tenant_id", tenant_id)
                    .set("detail", detail),
            )
            .await?;
        let row = db::query!("SELECT MAX(id) AS id FROM moox_tenancy_audit")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("audit write failed"))?;
        row.try_get("id")
    })
    .await
}

pub async fn record_activity(
    tenant_id: &str,
    action: &str,
    actor_id: i64,
    detail: &str,
) -> laravel::Result<i64> {
    crate::context::bind_current(async {
        db::table("moox_tenancy_activity")
            .insert(
                Values::new()
                    .set("tenant_id", tenant_id)
                    .set("action", action)
                    .set("actor_id", actor_id)
                    .set("detail", detail),
            )
            .await?;
        let row = db::query!("SELECT MAX(id) AS id FROM moox_tenancy_activity")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("activity write failed"))?;
        row.try_get("id")
    })
    .await
}

pub async fn central_has(id: i64) -> laravel::Result<bool> {
    crate::database::on_central(async {
        let row = db::query!("SELECT 1 AS present FROM moox_tenancy_audit WHERE id = {id}")
            .select_one()
            .await?;
        Ok(row.is_some())
    })
    .await
}

pub async fn activity_has(id: i64) -> laravel::Result<bool> {
    crate::context::bind_current(async {
        let row = db::query!("SELECT 1 AS present FROM moox_tenancy_activity WHERE id = {id}")
            .select_one()
            .await?;
        Ok(row.is_some())
    })
    .await
}
