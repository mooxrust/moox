use laravel::queue::{Next, Queueable, job, middleware};

use crate::context;
use crate::id::TenantId;

#[derive(Queueable)]
pub struct TouchTenant {
    pub tenant_id: TenantId,
    pub marker: String,
}

#[middleware]
pub async fn bind_tenant(next: Next, tenant_id: TenantId) -> laravel::Result<()> {
    let previous = context::snapshot();
    context::enter(tenant_id).await?;
    let result = context::run_tenant(async { next.run().await }).await;
    let restored = context::restore(previous).await;
    result?;
    restored
}

pub async fn enter_failed(tenant_id: TenantId) -> laravel::Result<context::Snapshot> {
    let previous = context::snapshot();
    context::enter(tenant_id).await?;
    Ok(previous)
}

pub async fn leave_failed(previous: context::Snapshot) -> laravel::Result<()> {
    let left = context::leave().await;
    let restored = context::restore(previous).await;
    left?;
    restored
}

#[job(name = "moox-tenancy.touch", tries = 1)]
impl TouchTenant {
    fn middleware(&self) -> impl laravel::queue::IntoMiddleware {
        bind_tenant(self.tenant_id.clone())
    }

    async fn handle(self) -> laravel::Result<()> {
        let tenant = context::require()?;
        if tenant != self.tenant_id {
            return Err(laravel::Error::msg("job tenant does not match the payload"));
        }
        laravel::db::table("moox_tenancy_activity")
            .insert(
                laravel::db::Values::new()
                    .set("tenant_id", tenant.as_str())
                    .set("action", "job.touch")
                    .set("actor_id", 0)
                    .set("detail", self.marker),
            )
            .await?;
        Ok(())
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        let previous = enter_failed(self.tenant_id).await?;
        leave_failed(previous).await
    }
}

pub async fn dispatch_touch(marker: &str) -> laravel::Result<()> {
    TouchTenant {
        tenant_id: context::require()?,
        marker: marker.to_owned(),
    }
    .dispatch()
    .await?;
    Ok(())
}
