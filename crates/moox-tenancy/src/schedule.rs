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
        let result = if crate::config::settings().mode()? == crate::config::Mode::Shared {
            laravel::db::transaction(async |_tx| {
                context::enter_from_context().await?;
                work().await
            })
            .await
        } else {
            work().await
        };
        context::leave().await?;
        result?;
    }
    Ok(())
}
