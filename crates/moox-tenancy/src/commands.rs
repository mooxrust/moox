use laravel::console::{Console, command};

use crate::id::TenantId;
use crate::store;

#[command("moox-tenancy:create")]
pub async fn create(
    #[arg(long)] id: String,
    #[arg(long)] name: String,
    #[arg(long)] host: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let tenant = store::create_tenant(TenantId::parse(id)?, &name, &host).await?;
    console.success(format!("Created tenant {}.", tenant.id));
    Ok(())
}

#[command("moox-tenancy:down")]
pub async fn down(#[arg(long)] id: String, console: &mut Console) -> laravel::Result<()> {
    store::set_tenant_down(&TenantId::parse(id)?, true).await?;
    console.success("Tenant is down.");
    Ok(())
}

#[command("moox-tenancy:delete")]
pub async fn delete(#[arg(long)] id: String, console: &mut Console) -> laravel::Result<()> {
    store::delete_tenant(&TenantId::parse(id)?).await?;
    console.success("Deleted tenant.");
    Ok(())
}
