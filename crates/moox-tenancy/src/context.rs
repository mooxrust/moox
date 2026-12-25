use std::future::Future;
use std::pin::Pin;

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
        State::Central => enter_central().await?,
        State::Tenant => {
            let id = snapshot
                .tenant
                .ok_or_else(|| laravel::Error::msg("tenant context is required"))?;
            enter(id).await?;
        }
        State::Outside => {}
    }
    rebind_rls().await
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
    Box::pin(enter_with_inner(id, allow_down)).await
}

async fn enter_with_inner(id: TenantId, allow_down: bool) -> laravel::Result<()> {
    let tenant = store::find(&id)
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant does not exist"))?;
    if tenant.down && !allow_down {
        return Err(laravel::Error::msg("tenant is down"));
    }
    if settings().mode()? == Mode::Database {
        database::use_tenant_connection(&id).await?;
    }
    leave().await?;
    laravel::context::add(STATE, "tenant".to_owned());
    laravel::context::add(TENANT, id.as_str().to_owned());
    Ok(())
}

pub async fn leave() -> laravel::Result<()> {
    laravel::context::forget(TENANT);
    laravel::context::forget(STATE);
    Ok(())
}

pub async fn bind_current<T: Send>(
    work: impl Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T> {
    bind_boxed(Box::pin(work)).await
}

async fn bind_boxed<T: Send>(
    work: Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + '_>>,
) -> laravel::Result<T> {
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
            database::use_tenant_connection(&id).await?;
            laravel::db::using_connection(database::connection_name(&id), work).await
        }
        (Mode::Shared, State::Central) => {
            laravel::db::transaction(async |_tx| {
                rls::reset().await?;
                work.await
            })
            .await
        }
        (Mode::Database, State::Central) => {
            laravel::db::using_connection(database::central_name(), work).await
        }
        _ => work.await,
    }
}

pub async fn within_tenant<T: Send>(
    id: TenantId,
    work: impl Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T> {
    within_tenant_boxed(id, Box::pin(work)).await
}

async fn within_tenant_boxed<T: Send>(
    id: TenantId,
    work: Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + '_>>,
) -> laravel::Result<T> {
    let previous = snapshot();
    if let Err(error) = enter(id).await {
        restore(previous).await?;
        return Err(error);
    }
    let result = bind_boxed(work).await;
    let restored = restore(previous).await;
    let value = result?;
    restored?;
    Ok(value)
}

pub async fn within_central<T: Send>(
    work: impl Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T> {
    within_central_boxed(Box::pin(work)).await
}

async fn within_central_boxed<T: Send>(
    work: Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + '_>>,
) -> laravel::Result<T> {
    let previous = snapshot();
    enter_central().await?;
    let result = bind_boxed(work).await;
    let restored = restore(previous).await;
    let value = result?;
    restored?;
    Ok(value)
}

async fn rebind_rls() -> laravel::Result<()> {
    if settings().mode()? != Mode::Shared {
        return Ok(());
    }
    match state() {
        State::Tenant => rls::apply(&require()?).await,
        State::Central | State::Outside => rls::reset().await,
    }
}
