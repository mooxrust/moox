use laravel::http::{Method, Request, Response, StatusCode};
use laravel::prelude::*;

use crate::access::Access;
use crate::project::{project_list, project_show};
use crate::query::{parse_list, parse_show};
use crate::registry::Registry;
use crate::resource_path;
use crate::write::parse_write;

pub async fn dispatch(
    access: Inject<dyn Access>,
    registry: Inject<Registry>,
    request: Request,
) -> laravel::Result<Response> {
    let admission = access.admit(&request).await?;
    let path = request.path();
    let definitions = registry.definitions();
    if path == "/api/admin/v1/openapi.json" {
        require_method(&request, Method::GET)?;
        return Ok(Json(crate::openapi::document_from(&definitions)).into_response());
    }
    if path == "/api/admin/v1/ui" {
        require_method(&request, Method::GET)?;
        let document = crate::ui_document(&definitions);
        crate::spec::validate_ui(&document)?;
        return Ok(Json(document).into_response());
    }
    if path == "/api/admin/v1/ui-schema" {
        require_method(&request, Method::GET)?;
        return Ok(Json(crate::ui_schema()).into_response());
    }
    if path == "/api/admin/v1/docs" {
        require_method(&request, Method::GET)?;
        let html = crate::docs::html(crate::openapi::document_from(&definitions));
        return Ok(laravel::view::Html::raw(html).into_response());
    }
    if path == crate::docs::SCRIPT_PATH {
        require_method(&request, Method::GET)?;
        return Ok(Response::new(crate::docs::script())
            .with_header("content-type", "application/javascript; charset=utf-8"));
    }
    for definition in &definitions {
        for endpoint in &definition.endpoints {
            if endpoint.path == path {
                require_method(&request, Method::GET)?;
                require_tenant(&admission)?;
                return (endpoint.handler)(request).await;
            }
        }
        for resource in &definition.resources {
            let base = resource_path(resource.api, definition.area, resource.name);
            if path == base {
                require_tenant(&admission)?;
                return match request.method() {
                    method if method == Method::GET => {
                        parse_list(resource, &request)?;
                        let body = (resource.list)(request).await?;
                        let projected =
                            project_list(&definitions, definition.area, resource, body)?;
                        Ok(Json(projected).into_response())
                    }
                    method if method == Method::POST => {
                        let input = parse_write(resource, &request, true)?;
                        check_unique(resource, None, &input).await?;
                        let body = (resource.create)(request, input).await?;
                        let projected =
                            project_show(&definitions, definition.area, resource, body)?;
                        Ok((StatusCode::CREATED, Json(projected)).into_response())
                    }
                    _ => Err(laravel::abort(405)),
                };
            }
            if let Some(id) = path.strip_prefix(&format!("{base}/"))
                && !id.contains('/')
            {
                require_tenant(&admission)?;
                let id = id.parse::<u64>().map_err(|_| laravel::abort(404))?;
                return match request.method() {
                    method if method == Method::GET => {
                        parse_show(resource, &request)?;
                        let body = (resource.show)(request, id).await?;
                        let projected =
                            project_show(&definitions, definition.area, resource, body)?;
                        Ok(Json(projected).into_response())
                    }
                    method if method == Method::PUT || method == Method::PATCH => {
                        let input = parse_write(resource, &request, false)?;
                        check_unique(resource, Some(id), &input).await?;
                        let body = (resource.update)(request, id, input).await?;
                        let projected =
                            project_show(&definitions, definition.area, resource, body)?;
                        Ok(Json(projected).into_response())
                    }
                    method if method == Method::DELETE => {
                        (resource.delete)(request, id).await?;
                        Ok(StatusCode::NO_CONTENT.into_response())
                    }
                    _ => Err(laravel::abort(405)),
                };
            }
        }
    }
    Err(laravel::abort(404))
}

fn require_method(request: &Request, method: Method) -> laravel::Result<()> {
    if request.method() == method {
        Ok(())
    } else {
        Err(laravel::abort(405))
    }
}

async fn check_unique(
    resource: &crate::definition::Resource,
    id: Option<u64>,
    input: &serde_json::Map<String, serde_json::Value>,
) -> laravel::Result<()> {
    if let Some(unique) = &resource.unique {
        unique(id, input.clone()).await?;
    }
    Ok(())
}

fn require_tenant(admission: &crate::access::Admission) -> laravel::Result<()> {
    if admission.requires_tenant && admission.tenant_id.is_none() {
        Err(laravel::abort(403))
    } else {
        Ok(())
    }
}
