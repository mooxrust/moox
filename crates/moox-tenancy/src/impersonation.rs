use laravel::auth::Auth;
use laravel::http::{Query, Redirect, Request};
use laravel::session::Session;

use crate::audit;
use crate::config::settings;
use crate::context::{self, State};
use crate::database;
use crate::store;
use crate::users::{self, User};

const FLAG: &str = "moox.impersonating";
const ACTOR: &str = "moox.impersonator";
const EXPIRES: &str = "moox.impersonation_expires";

#[laravel::input]
struct StartInput {
    tenant: String,
    user: i64,
}

#[laravel::query]
pub struct ConsumeQuery {
    token: String,
}

pub fn active(session: &Session) -> bool {
    session.get::<bool>(FLAG).unwrap_or(false)
}

pub fn banner(session: &Session) -> Option<String> {
    active(session).then(|| "Impersonation active".to_owned())
}

pub async fn start(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    if context::state() != State::Central {
        return Err(laravel::abort(404));
    }
    let actor = auth
        .user()
        .await?
        .ok_or_else(|| laravel::Error::msg("login required"))?;
    if !actor.super_admin {
        return Err(laravel::abort(403));
    }
    let input: StartInput = request.parse()?;
    let tenant = store::find_active(&crate::id::TenantId::parse(&input.tenant)?).await?;
    let host = store::host_for(&tenant.id).await?;
    let tenant_id = tenant.id.clone();
    let target = context::within_tenant(tenant_id.clone(), async {
        users::find_tenant_user(input.user)
            .await?
            .ok_or_else(|| laravel::Error::msg("tenant user does not exist"))
    })
    .await?;
    let audit_id = audit::record_central(
        "impersonation.start",
        actor.id,
        Some(tenant.id.as_str()),
        &target.email,
    )
    .await?;
    let activity_id = context::within_tenant(tenant_id.clone(), async {
        audit::record_activity(
            tenant_id.as_str(),
            "impersonation.start",
            actor.id,
            &target.email,
        )
        .await
    })
    .await?;
    if !audit::central_has(audit_id).await? || !activity_has(tenant_id.clone(), activity_id).await?
    {
        return Err(laravel::abort(500));
    }
    let token = laravel::str::random(40);
    let expires =
        laravel::now().timestamp().as_second() + i64::from(settings().impersonation_minutes) * 60;
    let tenant_key = tenant.id.as_str().to_owned();
    let user_id = target.id;
    let actor_id = actor.id;
    database::on_central(async {
        laravel::db::table("moox_tenancy_impersonation_tokens")
            .insert(
                laravel::db::Values::new()
                    .set("token", token.as_str())
                    .set("tenant_id", tenant_key.as_str())
                    .set("user_id", user_id)
                    .set("actor_id", actor_id)
                    .set("expires_at", expires)
                    .set("consumed", false),
            )
            .await?;
        Ok(())
    })
    .await?;
    let scheme = if request.is_secure() { "https" } else { "http" };
    Ok(Redirect::to(format!(
        "{scheme}://{host}/tenancy/impersonate/consume?token={token}"
    )))
}

async fn activity_has(tenant: crate::id::TenantId, id: i64) -> laravel::Result<bool> {
    context::within_tenant(tenant, async { audit::activity_has(id).await }).await
}

pub async fn consume(
    auth: Auth<User>,
    session: Session,
    Query(query): Query<ConsumeQuery>,
    request: Request,
) -> laravel::Result<Redirect> {
    if context::state() != State::Tenant {
        return Err(laravel::abort(404));
    }
    let tenant = context::require()?;
    let token = query.token;
    let tenant_id = tenant.as_str().to_owned();
    let now = laravel::now().timestamp().as_second();
    let row = database::on_central(async {
        laravel::db::query!(
            "UPDATE moox_tenancy_impersonation_tokens SET consumed = true WHERE token = {token} AND tenant_id = {tenant_id} AND consumed = false AND expires_at >= {now} RETURNING tenant_id, user_id, actor_id, expires_at"
        )
        .select_one()
        .await
    })
    .await?
    .ok_or_else(|| laravel::abort(403))?;
    let user_id: i64 = row.try_get("user_id")?;
    let actor_id: i64 = row.try_get("actor_id")?;
    let expires_at: i64 = row.try_get("expires_at")?;
    let target = users::find_tenant_user(user_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("tenant user does not exist"))?;
    audit::record_central(
        "impersonation.consume",
        actor_id,
        Some(tenant.as_str()),
        &target.email,
    )
    .await?;
    audit::record_activity(
        tenant.as_str(),
        "impersonation.consume",
        actor_id,
        &target.email,
    )
    .await?;
    auth.login(&target).await?;
    session.put(ACTOR, actor_id);
    session.put(FLAG, true);
    session.put(EXPIRES, expires_at);
    session.put(crate::SESSION_HOST, request.host().to_ascii_lowercase());
    Ok(Redirect::to("/tenancy/me"))
}

pub async fn stop(
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    if active(&session) {
        let actor = actor_id(&session).unwrap_or(0);
        let tenant = context::current();
        let detail = auth
            .user()
            .await?
            .map(|user| user.email)
            .unwrap_or_else(|| "impersonation.stop".to_owned());
        audit::record_central(
            "impersonation.stop",
            actor,
            tenant.as_ref().map(crate::id::TenantId::as_str),
            &detail,
        )
        .await?;
        if let Some(tenant) = tenant {
            audit::record_activity(tenant.as_str(), "impersonation.stop", actor, &detail).await?;
        }
    }
    session.forget(FLAG);
    session.forget(ACTOR);
    session.forget(EXPIRES);
    session.forget(crate::SESSION_HOST);
    auth.logout().await?;
    let host = settings().central_host;
    let scheme = if request.is_secure() { "https" } else { "http" };
    Ok(Redirect::to(format!("{scheme}://{host}/tenancy/me")))
}

pub async fn record_expired(actor: i64) -> laravel::Result<()> {
    let tenant = context::current();
    audit::record_central(
        "impersonation.expired",
        actor,
        tenant.as_ref().map(crate::id::TenantId::as_str),
        "impersonation.expired",
    )
    .await?;
    if let Some(tenant) = tenant {
        audit::record_activity(
            tenant.as_str(),
            "impersonation.expired",
            actor,
            "impersonation.expired",
        )
        .await?;
    }
    Ok(())
}

pub fn expired(session: &Session) -> bool {
    let expires = session.get::<i64>(EXPIRES).unwrap_or(0);
    laravel::now().timestamp().as_second() > expires
}

pub async fn enforce(session: &Session, auth: &Auth<User>) -> laravel::Result<()> {
    if !active(session) {
        return Ok(());
    }
    if expired(session) {
        auth.logout().await?;
        session.forget(FLAG);
        session.forget(ACTOR);
        session.forget(EXPIRES);
        return Err(laravel::abort(401));
    }
    Ok(())
}

pub fn actor_id(session: &Session) -> Option<i64> {
    session.get::<i64>(ACTOR)
}
