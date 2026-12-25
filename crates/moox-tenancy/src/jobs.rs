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
    context::within_tenant(tenant_id, async { next.run().await }).await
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
        context::within_tenant(self.tenant_id, async { Ok(()) }).await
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
