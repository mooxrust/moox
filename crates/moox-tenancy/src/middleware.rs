use laravel::http::{Middleware, Next, Request, Response};

use crate::config::settings;
use crate::context;
use crate::store;

pub struct ResolveTenant;

impl Middleware for ResolveTenant {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.path() == "/up" {
            return Ok(next.run(request).await);
        }
        let host = request.host().to_ascii_lowercase();
        let central = settings().central_host.trim().to_ascii_lowercase();
        if host == central {
            context::enter_central().await?;
            let response = next.run(request).await;
            context::leave().await?;
            return Ok(response);
        }
        let Some(tenant) = store::find_by_host(&host).await? else {
            return Err(laravel::abort(404));
        };
        if tenant.down {
            return Err(laravel::abort(404));
        }
        context::enter(tenant.id.clone()).await?;
        let result = if crate::config::settings().mode()? == crate::config::Mode::Shared {
            laravel::db::transaction(async |_tx| {
                context::enter_from_context().await?;
                Ok(next.run(request).await)
            })
            .await
        } else {
            Ok(next.run(request).await)
        };
        context::leave().await?;
        result
    }
}
