use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use moox_core::{InstallStep, InstallerRegistry};

use crate::config::settings;
use crate::users;

pub struct TenancyInstall;

impl InstallStep for TenancyInstall {
    fn name(&self) -> &'static str {
        "tenancy"
    }

    fn priority(&self) -> i32 {
        50
    }

    fn install(&self) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + '_>> {
        Box::pin(async move {
            laravel::db::migrate().await?;
            if crate::config::settings().mode()? == crate::config::Mode::Shared {
                crate::rls::protect_registered().await?;
            }
            let settings = settings();
            if settings.super_admin_email.trim().is_empty()
                || settings.super_admin_password.is_empty()
            {
                return Err(laravel::Error::msg(
                    "MOOX_TENANCY_SUPER_ADMIN_EMAIL and MOOX_TENANCY_SUPER_ADMIN_PASSWORD are required",
                ));
            }
            if users::find_super_admin_email(&settings.super_admin_email)
                .await?
                .is_none()
            {
                users::create_super_admin(
                    &settings.super_admin_name,
                    &settings.super_admin_email,
                    &settings.super_admin_password,
                )
                .await?;
            }
            mark_complete().await?;
            Ok(())
        })
    }
}

pub async fn complete() -> laravel::Result<bool> {
    crate::database::on_central(async {
        if !laravel::db::default_connection()?
            .schema()
            .has_table("moox_tenancy_settings")
            .await?
        {
            return Ok(false);
        }
        let key = "tenancy_installed";
        let row = laravel::db::query!("SELECT value FROM moox_tenancy_settings WHERE key = {key}")
            .select_one()
            .await?;
        if row
            .map(|row| row.try_get::<String>("value"))
            .transpose()?
            .as_deref()
            == Some("1")
        {
            return Ok(true);
        }
        if laravel::db::default_connection()?
            .schema()
            .has_column("users", "super_admin")
            .await?
        {
            let existing =
                laravel::db::query!("SELECT id FROM users WHERE super_admin = true LIMIT 1")
                    .select_one()
                    .await?;
            if existing.is_some() {
                mark_complete_on_current().await?;
                return Ok(true);
            }
        }
        Ok(false)
    })
    .await
}

async fn mark_complete() -> laravel::Result<()> {
    crate::database::on_central(mark_complete_on_current()).await
}

async fn mark_complete_on_current() -> laravel::Result<()> {
    let key = "tenancy_installed";
    let value = "1";
    laravel::db::query!(
        "INSERT INTO moox_tenancy_settings (key, value) VALUES ({key}, {value}) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .statement()
    .await?;
    Ok(())
}

pub async fn register() -> laravel::Result<()> {
    let registry = laravel::resolve::<InstallerRegistry>().await?;
    registry.add(Arc::new(TenancyInstall));
    Ok(())
}
