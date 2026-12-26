use laravel::http::{Request, Response};
use laravel::prelude::*;
use utoipa_scalar::Scalar;

use crate::access::Access;
use crate::query::parse_list;
use crate::registry;
use crate::resource_path;

pub async fn dispatch(access: Inject<dyn Access>, request: Request) -> laravel::Result<Response> {
    access.admit(&request).await?;
    let path = request.path();
    if path == "/api/admin/v1/openapi.json" {
        return Ok(Json(crate::openapi::document()).into_response());
    }
    if path == "/api/admin/v1/ui" {
        let document = crate::ui_document();
        crate::spec::validate_ui(&document)?;
        return Ok(Json(document).into_response());
    }
    if path == "/api/admin/v1/ui-schema" {
        return Ok(Json(crate::ui_schema()).into_response());
    }
    if path == "/api/admin/v1/docs" {
        let html = Scalar::new(crate::openapi::document()).to_html();
        return Ok(laravel::view::Html::raw(html).into_response());
    }
    for definition in registry::registered() {
        for endpoint in &definition.endpoints {
            if endpoint.path == path {
                return (endpoint.handler)(request).await;
            }
        }
        for resource in &definition.resources {
            let base = resource_path(resource.api, definition.area, resource.name);
            if path == base {
                parse_list(resource, &request)?;
                let body = (resource.list)(request).await?;
                return Ok(Json(body).into_response());
            }
            if let Some(id) = path.strip_prefix(&format!("{base}/"))
                && !id.contains('/')
            {
                let id = id.parse::<u64>().map_err(|_| laravel::abort(404))?;
                let body = (resource.show)(request, id).await?;
                return Ok(Json(body).into_response());
            }
        }
    }
    Err(laravel::abort(404))
}
