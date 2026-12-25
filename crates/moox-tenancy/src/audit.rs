use laravel::db;

pub async fn record_central(
    action: &str,
    actor_id: i64,
    tenant_id: Option<&str>,
    detail: &str,
) -> laravel::Result<i64> {
    let action = action.to_owned();
    let tenant_id = tenant_id.map(str::to_owned);
    let detail = detail.to_owned();
    crate::database::on_central(async {
        let row = db::query!(
            "INSERT INTO moox_tenancy_audit (action, actor_id, tenant_id, detail) VALUES ({action}, {actor_id}, {tenant_id}, {detail}) RETURNING id"
        )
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
    let tenant_id = tenant_id.to_owned();
    let action = action.to_owned();
    let detail = detail.to_owned();
    crate::context::bind_current(async {
        let row = db::query!(
            "INSERT INTO moox_tenancy_activity (tenant_id, action, actor_id, detail) VALUES ({tenant_id}, {action}, {actor_id}, {detail}) RETURNING id"
        )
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
