use std::future::Future;

use crate::config::{Mode, settings};
use crate::database;
use crate::id::TenantId;
use crate::rls;
use crate::store;

const STATE: &str = "moox.tenancy.state";
const TENANT: &str = "moox.tenancy.id";

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Outside,
    Central,
    Tenant,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    state: State,
    tenant: Option<TenantId>,
}

pub fn current() -> Option<TenantId> {
    laravel::context::get::<String>(TENANT).and_then(|value| TenantId::parse(value).ok())
}

pub fn state() -> State {
    match laravel::context::get::<String>(STATE).as_deref() {
        Some("central") => State::Central,
        Some("tenant") => State::Tenant,
        _ => State::Outside,
    }
}

pub fn require() -> laravel::Result<TenantId> {
    current().ok_or_else(|| laravel::Error::msg("tenant context is required"))
}

pub fn snapshot() -> Snapshot {
    Snapshot {
        state: state(),
        tenant: current(),
    }
}

pub async fn restore(snapshot: Snapshot) -> laravel::Result<()> {
    leave().await?;
    match snapshot.state {
        State::Central => enter_central().await,
        State::Tenant => {
            let id = snapshot
                .tenant
                .ok_or_else(|| laravel::Error::msg("tenant context is required"))?;
            enter(id).await
        }
        State::Outside => Ok(()),
    }
}

pub async fn enter_central() -> laravel::Result<()> {
    leave().await?;
    laravel::context::add(STATE, "central".to_owned());
    laravel::context::forget(TENANT);
    Ok(())
}

pub async fn enter(id: TenantId) -> laravel::Result<()> {
    enter_with(id, false).await
}

pub async fn enter_including_down(id: TenantId) -> laravel::Result<()> {
    enter_with(id, true).await
}

async fn enter_with(id: TenantId, allow_down: bool) -> laravel::Result<()> {
    let tenant = store::find(&id)
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant does not exist"))?;
    if tenant.down && !allow_down {
        return Err(laravel::Error::msg("tenant is down"));
    }
    leave().await?;
    laravel::context::add(STATE, "tenant".to_owned());
    laravel::context::add(TENANT, id.as_str().to_owned());
    if settings().mode()? == Mode::Database {
        database::register_tenant_connection(&id).await?;
    }
    Ok(())
}

pub async fn enter_from_context() -> laravel::Result<()> {
    match state() {
        State::Tenant => {
            let id = require()?;
            if settings().mode()? == Mode::Database {
                database::register_tenant_connection(&id).await?;
            }
            Ok(())
        }
        State::Central | State::Outside => Ok(()),
    }
}

pub async fn leave() -> laravel::Result<()> {
    laravel::context::forget(TENANT);
    laravel::context::forget(STATE);
    Ok(())
}

pub async fn bind_current<T>(work: impl Future<Output = laravel::Result<T>>) -> laravel::Result<T> {
    match (settings().mode()?, state()) {
        (Mode::Shared, State::Tenant) => {
            laravel::db::transaction(async |_tx| {
                let id = require()?;
                rls::apply(&id).await?;
                work.await
            })
            .await
        }
        (Mode::Database, State::Tenant) => {
            let id = require()?;
            database::register_tenant_connection(&id).await?;
            laravel::db::using_connection(database::connection_name(&id), work).await
        }
        _ => work.await,
    }
}

pub async fn within_tenant<T>(
    id: TenantId,
    work: impl Future<Output = laravel::Result<T>>,
) -> laravel::Result<T> {
    enter(id).await?;
    let result = bind_current(work).await;
    let left = leave().await;
    let value = result?;
    left?;
    Ok(value)
}
