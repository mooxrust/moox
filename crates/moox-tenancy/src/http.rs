use laravel::auth::Auth;
use laravel::http::{Redirect, Request};
use laravel::prelude::*;
use laravel::session::Session;

use crate::audit;
use crate::context::{self, State};
use crate::impersonation;
use crate::store;
use crate::users::{self, User};

#[laravel::input]
struct LoginInput {
    email: String,
    password: String,
}

#[laravel::input]
struct UserInput {
    name: String,
    email: String,
    password: String,
}

#[laravel::input]
struct SettingInput {
    key: String,
    value: String,
}

pub async fn current() -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({
        "state": match context::state() {
            State::Central => "central",
            State::Tenant => "tenant",
            State::Outside => "outside",
        },
        "tenant": context::current().map(|id| id.as_str().to_owned()),
    })))
}

pub async fn tenants(auth: Auth<User>) -> laravel::Result<Json<Vec<serde_json::Value>>> {
    if context::state() != State::Central {
        return Err(laravel::abort(404));
    }
    let actor = auth.user().await?.ok_or_else(|| laravel::abort(401))?;
    if !actor.super_admin {
        return Err(laravel::abort(403));
    }
    let tenants = store::list_tenants().await?;
    Ok(Json(
        tenants
            .into_iter()
            .map(|tenant| {
                serde_json::json!({
                    "id": tenant.id.as_str(),
                    "name": tenant.name,
                    "down": tenant.down,
                })
            })
            .collect(),
    ))
}

pub async fn login(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let input: LoginInput = request.parse()?;
    let password = laravel::hash::Password::from(input.password);
    let user = auth.attempt(&input.email, &password).await?;
    if user.disabled {
        auth.logout().await?;
        return Err(laravel::abort(403));
    }
    if context::state() == State::Central && !user.super_admin {
        auth.logout().await?;
        return Err(laravel::abort(403));
    }
    if context::state() == State::Tenant && user.super_admin {
        auth.logout().await?;
        return Err(laravel::abort(403));
    }
    Ok(Redirect::to("/tenancy/me"))
}

pub async fn logout(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    if impersonation::active(&session) {
        return impersonation::stop(auth, session).await;
    }
    auth.logout().await?;
    Ok(Redirect::to("/tenancy/login"))
}

pub async fn me(auth: Auth<User>, session: Session) -> laravel::Result<Json<serde_json::Value>> {
    impersonation::enforce(&session, &auth).await?;
    let user = auth.user().await?;
    Ok(Json(serde_json::json!({
        "user": user.as_ref().map(|user| serde_json::json!({
            "id": user.id,
            "email": user.email,
            "super_admin": user.super_admin,
        })),
        "impersonating": impersonation::active(&session),
        "impersonator": impersonation::actor_id(&session),
        "banner": impersonation::banner(&session),
    })))
}

pub async fn start_impersonation(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    impersonation::start(auth, request).await
}

pub async fn consume_impersonation(
    auth: Auth<User>,
    session: Session,
    query: laravel::http::Query<impersonation::ConsumeQuery>,
) -> laravel::Result<Redirect> {
    impersonation::consume(auth, session, query).await
}

pub async fn stop_impersonation(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    impersonation::stop(auth, session).await
}

pub async fn login_form() -> &'static str {
    "login"
}

pub async fn create_tenant_user(
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = context::require()?;
    let actor = auth.user().await?.ok_or_else(|| laravel::abort(401))?;
    if actor.super_admin || actor.tenant_id.as_deref() != Some(tenant.as_str()) {
        return Err(laravel::abort(403));
    }
    let input: UserInput = request.parse()?;
    let user =
        users::create_tenant_user(tenant.as_str(), &input.name, &input.email, &input.password)
            .await?;
    Ok(Json(serde_json::json!({
        "id": user.id,
        "email": user.email,
        "tenant_id": user.tenant_id,
    })))
}

pub async fn write_central_setting(
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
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
    let input: SettingInput = request.parse()?;
    let key = input.key.clone();
    let value = input.value.clone();
    laravel::db::query!(
        "INSERT INTO moox_tenancy_settings (key, value) VALUES ({key}, {value}) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .statement()
    .await?;
    audit::record_central("settings.update", actor.id, None, &input.key).await?;
    Ok(Json(
        serde_json::json!({ "key": input.key, "value": input.value }),
    ))
}
