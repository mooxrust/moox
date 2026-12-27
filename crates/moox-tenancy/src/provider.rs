use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::{Mode, Settings};
use crate::database;
use crate::http;
use crate::install;
use crate::middleware::ResolveTenant;
use crate::rls;
use crate::tables;

pub struct TenancyProvider;

impl ServiceProvider for TenancyProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        if config.section::<Settings>().mode().ok() == Some(Mode::Database) {
            database::configure_central(config);
        }
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.singleton(async |_| Ok(crate::Users));
        app.singleton_as(async |_| {
            Ok(std::sync::Arc::new(crate::access::TenancyAccess)
                as std::sync::Arc<dyn moox_api::Access>)
        });
        app.migrations().add(crate::migrations());
        app.middleware().append(ResolveTenant);
        app.middleware().web(|web| {
            web.append(crate::middleware::BindSessionHost);
            web.append(crate::middleware::EnforceImpersonation);
            web.append(crate::middleware::EnforceActiveUser);
        });
        app.routing().web(|route| {
            route.get("/tenancy/login", http::login_form);
            route.post("/tenancy/login", http::login);
            route.post("/tenancy/logout", http::logout);
            route.get("/tenancy/me", http::me);
            route.post("/tenancy/impersonate", http::start_impersonation);
            route.get("/tenancy/impersonate/consume", http::consume_impersonation);
            route.post("/tenancy/impersonate/stop", http::stop_impersonation);
            route.get("/tenancy/tenants", http::tenants);
            route.post("/tenancy/settings", http::write_central_setting);
        });
        app.routing().api(|route| {
            route.get("/tenancy", http::current);
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let settings = app.config().section::<Settings>();
        settings.validate()?;
        tables::register_defaults();
        match settings.mode()? {
            Mode::Shared => {
                rls::refuse_bypass_role().await?;
                if rls::schema_ready().await? {
                    rls::protect_registered().await?;
                }
            }
            Mode::Database => {
                database::prepare_central().await?;
                refuse_tenant_queue(app)?;
            }
        }
        install::register().await
    }
}

fn refuse_tenant_queue(app: &Container) -> laravel::Result<()> {
    let queue = app.config().section::<laravel::config::queue::Queue>();
    if queue.default != "database" {
        return Ok(());
    }
    let Some(connection) = queue.connections.get("database") else {
        return Ok(());
    };
    let laravel::config::queue::ConnectionConfig::Database(database) = connection else {
        return Ok(());
    };
    if database.connection.as_deref() != Some(database::central_name()) {
        return Err(laravel::Error::msg(
            "database-per-tenant mode needs DB_QUEUE_CONNECTION=moox_tenancy_central",
        ));
    }
    if let laravel::config::queue::FailedJobs::Database(failed) = &queue.failed
        && failed.connection.as_deref() != Some(database::central_name())
    {
        return Err(laravel::Error::msg(
            "database-per-tenant mode needs DB_QUEUE_FAILED_CONNECTION=moox_tenancy_central",
        ));
    }
    Ok(())
}
