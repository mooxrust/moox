use crate::context;
use crate::store;

pub async fn for_each_tenant<F, Fut>(mut work: F) -> laravel::Result<()>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = laravel::Result<()>> + Send,
{
    let tenants = store::list_tenants().await?;
    for tenant in tenants {
        if tenant.down {
            continue;
        }
        context::within_tenant(tenant.id, work()).await?;
    }
    Ok(())
}
