use laravel::db::seeder;

#[seeder(without_events)]
pub async fn admin() -> laravel::Result<()> {
    if !laravel::config().app.env.is_local() {
        return Err(laravel::Error::msg(
            "the admin seeder runs only in the local environment",
        ));
    }
    let tenant = moox_tenancy::TenantId::parse("demo")?;
    if moox_tenancy::find_tenant("demo").await?.is_none() {
        moox_tenancy::create_tenant(tenant.clone(), "Demo", "demo.moox-test.test").await?;
    }
    moox_tenancy::within_tenant(tenant, async {
        match moox_tenancy::users_create_admin_for_test("demo", "admin@demo.moox-test.test").await {
            Ok(_) => Ok(()),
            Err(error) if error.to_string().contains("email already exists") => Ok(()),
            Err(error) => Err(error),
        }
    })
    .await
}
