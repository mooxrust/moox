use async_trait::async_trait;
use laravel::http::Request;
use moox_api::{Access, Admission};

use crate::context::{self, State};
use crate::impersonation;
use crate::users::{self, User};

pub struct TenancyAccess;

#[async_trait]
impl Access for TenancyAccess {
    async fn admit(&self, request: &Request) -> laravel::Result<Admission> {
        let session = request.session()?;
        if impersonation::active(session) {
            if impersonation::expired(session) {
                return Err(laravel::abort(401));
            }
            if context::state() != State::Tenant {
                return Err(laravel::abort(403));
            }
            let tenant_id = context::current()
                .map(|id| id.as_str().to_owned())
                .ok_or_else(|| laravel::abort(403))?;
            let user = request
                .user::<User>()
                .await?
                .ok_or_else(|| laravel::abort(401))?;
            if user.tenant_id.as_deref() != Some(tenant_id.as_str()) {
                return Err(laravel::abort(403));
            }
            let actor_id = impersonation::actor_id(session).ok_or_else(|| laravel::abort(401))?;
            let actor = users::find_super_admin(actor_id)
                .await?
                .ok_or_else(|| laravel::abort(403))?;
            if actor.disabled || !actor.super_admin {
                return Err(laravel::abort(403));
            }
            return Ok(Admission {
                actor_id: actor.id,
                tenant_id: Some(tenant_id),
                requires_tenant: true,
            });
        }
        let user = request
            .user::<User>()
            .await?
            .ok_or_else(|| laravel::abort(401))?;
        if user.disabled {
            return Err(laravel::abort(401));
        }
        if user.super_admin {
            if context::state() != State::Central {
                return Err(laravel::abort(403));
            }
            return Ok(Admission {
                actor_id: user.id,
                tenant_id: None,
                requires_tenant: true,
            });
        }
        if user.admin {
            let tenant_id = user.tenant_id.clone().ok_or_else(|| laravel::abort(403))?;
            if context::current()
                .map(|id| id.as_str().to_owned())
                .as_deref()
                != Some(tenant_id.as_str())
            {
                return Err(laravel::abort(403));
            }
            return Ok(Admission {
                actor_id: user.id,
                tenant_id: Some(tenant_id),
                requires_tenant: true,
            });
        }
        Err(laravel::abort(403))
    }
}
