mod admin;
mod posts;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

pub use posts::posts;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if std::env::var("MOOX_TENANCY_MODE").is_err() {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    posts().await?;
    if laravel::config().app.env.is_local() {
        admin::admin().await?;
    }

    Ok(())
}
