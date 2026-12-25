use laravel::db::seeder;

use moox_test_crate::{Post, Tag};

#[seeder(without_events)]
pub async fn posts() -> laravel::Result<()> {
    if std::env::var("MOOX_TENANCY_MODE").is_ok() {
        let tenant = moox_tenancy::TenantId::parse("demo")?;
        if moox_tenancy::find_tenant("demo").await?.is_none() {
            moox_tenancy::create_tenant(tenant.clone(), "Demo", "demo.moox-test.test").await?;
        }
        return moox_tenancy::within_tenant(tenant, seed_posts()).await;
    }
    seed_posts().await
}

async fn seed_posts() -> laravel::Result<()> {
    let tags = Tag::factory().count(8).create().await?;
    let posts = Post::factory().count(24).create().await?;

    for (index, post) in posts.iter().enumerate() {
        let count = (index % 3) + 1;
        let selected: Vec<&Tag> = (0..count).map(|offset| &tags[(index + offset) % tags.len()]).collect();
        post.tags().attach(selected).await?;
    }

    Ok(())
}
