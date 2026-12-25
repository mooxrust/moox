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
                .is_some()
            {
                return Ok(());
            }
            users::create_super_admin(
                &settings.super_admin_name,
                &settings.super_admin_email,
                &settings.super_admin_password,
            )
            .await?;
            Ok(())
        })
    }
}

pub async fn register() -> laravel::Result<()> {
    let registry = laravel::resolve::<InstallerRegistry>().await?;
    registry.add(Arc::new(TenancyInstall));
    Ok(())
}
