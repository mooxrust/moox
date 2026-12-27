use laravel::http::{Method, Request, Response};
use laravel::prelude::*;
use utoipa_scalar::Scalar;

use crate::access::Access;
use crate::project::{project_list, project_show};
use crate::query::{parse_list, parse_show};
use crate::registry::Registry;
use crate::resource_path;

pub async fn dispatch(
    access: Inject<dyn Access>,
    registry: Inject<Registry>,
    request: Request,
) -> laravel::Result<Response> {
    let admission = access.admit(&request).await?;
    let path = request.path();
    let definitions = registry.definitions();
    if path == "/api/admin/v1/openapi.json" {
        require_get(&request)?;
        return Ok(Json(crate::openapi::document_from(&definitions)).into_response());
    }
    if path == "/api/admin/v1/ui" {
        require_get(&request)?;
        let document = crate::ui_document(&definitions);
        crate::spec::validate_ui(&document)?;
        return Ok(Json(document).into_response());
    }
    if path == "/api/admin/v1/ui-schema" {
        require_get(&request)?;
        return Ok(Json(crate::ui_schema()).into_response());
    }
    if path == "/api/admin/v1/docs" {
        require_get(&request)?;
        let html = Scalar::new(crate::openapi::document_from(&definitions)).to_html();
        return Ok(laravel::view::Html::raw(html).into_response());
    }
    for definition in &definitions {
        for endpoint in &definition.endpoints {
            if endpoint.path == path {
                require_get(&request)?;
                require_tenant(&admission)?;
                return (endpoint.handler)(request).await;
            }
        }
        for resource in &definition.resources {
            let base = resource_path(resource.api, definition.area, resource.name);
            if path == base {
                require_get(&request)?;
                require_tenant(&admission)?;
                parse_list(resource, &request)?;
                let body = (resource.list)(request).await?;
                let projected = project_list(&definitions, definition.area, resource, body)?;
                return Ok(Json(projected).into_response());
            }
            if let Some(id) = path.strip_prefix(&format!("{base}/"))
                && !id.contains('/')
            {
                require_get(&request)?;
                require_tenant(&admission)?;
                parse_show(resource, &request)?;
                let id = id.parse::<u64>().map_err(|_| laravel::abort(404))?;
                let body = (resource.show)(request, id).await?;
                let projected = project_show(&definitions, definition.area, resource, body)?;
                return Ok(Json(projected).into_response());
            }
        }
    }
    Err(laravel::abort(404))
}

fn require_get(request: &Request) -> laravel::Result<()> {
    if request.method() == Method::GET {
        Ok(())
    } else {
        Err(laravel::abort(405))
    }
}

fn require_tenant(admission: &crate::access::Admission) -> laravel::Result<()> {
    if admission.requires_tenant && admission.tenant_id.is_none() {
        Err(laravel::abort(403))
    } else {
        Ok(())
    }
}
