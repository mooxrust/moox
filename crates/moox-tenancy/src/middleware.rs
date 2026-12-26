use std::sync::Mutex;

use laravel::http::{Middleware, Next, Request, Response};

use crate::config::settings;
use crate::context::{self, State};
use crate::impersonation;
use crate::store;
use crate::users::User;

pub struct ResolveTenant;

impl Middleware for ResolveTenant {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.path() == "/up" {
            return Ok(next.run(request).await);
        }
        if !crate::rls::ready_to_serve().await? {
            return Err(laravel::abort(503));
        }
        let previous = context::snapshot();
        let result = resolve_and_run(request, next).await;
        let restored = context::restore(previous).await;
        let response = result?;
        restored?;
        Ok(response)
    }
}

async fn resolve_and_run(request: Request, next: Next) -> laravel::Result<Response> {
    Box::pin(resolve_and_run_inner(request, next)).await
}

async fn resolve_and_run_inner(request: Request, next: Next) -> laravel::Result<Response> {
    let host = request.host().to_ascii_lowercase();
    let central = settings().central_host.trim().to_ascii_lowercase();
    if host == central {
        context::enter_central().await?;
        return run_request(next, request).await;
    }
    let Some(tenant) = store::find_by_host(&host).await? else {
        return Err(laravel::abort(404));
    };
    if tenant.down {
        return Err(laravel::abort(404));
    }
    context::enter(tenant.id.clone()).await?;
    run_request(next, request).await
}

async fn run_request(next: Next, request: Request) -> laravel::Result<Response> {
    Box::pin(run_request_inner(next, request)).await
}

async fn run_request_inner(next: Next, request: Request) -> laravel::Result<Response> {
    if settings().mode()? == crate::config::Mode::Shared
        && matches!(context::state(), State::Central | State::Tenant)
    {
        let failed = Mutex::new(None);
        let result = context::bind_current(async {
            let response = next.run(request).await;
            if response.status().is_server_error() {
                *failed.lock().unwrap_or_else(|error| error.into_inner()) = Some(response);
                return Err(laravel::Error::msg("request failed"));
            }
            Ok(response)
        })
        .await;
        return match result {
            Ok(response) => Ok(response),
            Err(error) => failed
                .into_inner()
                .unwrap_or_else(|poison| poison.into_inner())
                .ok_or(error),
        };
    }
    context::bind_current(async { Ok(next.run(request).await) }).await
}

pub struct BindSessionHost;

impl Middleware for BindSessionHost {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if let Ok(session) = request.session()
            && session.get::<serde_json::Value>("_auth.web").is_some()
        {
            let host = request.host().to_ascii_lowercase();
            match session.get::<String>(crate::SESSION_HOST) {
                Some(bound) if bound == host => {}
                Some(_) => return Err(laravel::abort(401)),
                None => session.invalidate()?,
            }
        }
        Ok(next.run(request).await)
    }
}

pub struct EnforceImpersonation;

impl Middleware for EnforceImpersonation {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if let Ok(session) = request.session()
            && impersonation::active(session)
            && impersonation::expired(session)
        {
            let actor = impersonation::actor_id(session).ok_or_else(|| laravel::abort(401))?;
            impersonation::record_expired(actor).await?;
            session.invalidate()?;
            return Err(laravel::abort(401));
        }
        Ok(next.run(request).await)
    }
}

pub struct EnforceActiveUser;

impl Middleware for EnforceActiveUser {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if let Ok(session) = request.session()
            && impersonation::active(session)
        {
            return Ok(next.run(request).await);
        }
        if let Some(user) = request.user::<User>().await?
            && user.disabled
        {
            if let Ok(session) = request.session() {
                session.invalidate()?;
            }
            return Err(laravel::abort(401));
        }
        Ok(next.run(request).await)
    }
}
