use crate::context;
use crate::store;

pub async fn for_each_tenant<F, Fut>(mut work: F) -> laravel::Result<()>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = laravel::Result<()>>,
{
    let tenants = store::list_tenants().await?;
    for tenant in tenants {
        if tenant.down {
            continue;
        }
        context::enter(tenant.id).await?;
        let result = context::bind_current(work()).await;
        context::leave().await?;
        result?;
    }
    Ok(())
}
