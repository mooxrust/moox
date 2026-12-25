use laravel::db::{self, Values};

pub async fn record_central(
    action: &str,
    actor_id: i64,
    tenant_id: Option<&str>,
    detail: &str,
) -> laravel::Result<()> {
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
        Ok(())
    })
    .await
}

pub async fn record_activity(
    tenant_id: &str,
    action: &str,
    actor_id: i64,
    detail: &str,
) -> laravel::Result<()> {
    db::table("moox_tenancy_activity")
        .insert(
            Values::new()
                .set("tenant_id", tenant_id)
                .set("action", action)
                .set("actor_id", actor_id)
                .set("detail", detail),
        )
        .await?;
    Ok(())
}

pub async fn central_count(action: &str) -> laravel::Result<i64> {
    let action = action.to_owned();
    crate::database::on_central(async {
        let row =
            db::query!("SELECT COUNT(*) AS total FROM moox_tenancy_audit WHERE action = {action}")
                .select_one()
                .await?
                .ok_or_else(|| laravel::Error::msg("audit count failed"))?;
        row.try_get("total")
    })
    .await
}

pub async fn activity_count(action: &str) -> laravel::Result<i64> {
    let action = action.to_owned();
    let row =
        db::query!("SELECT COUNT(*) AS total FROM moox_tenancy_activity WHERE action = {action}")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("activity count failed"))?;
    row.try_get("total")
}
