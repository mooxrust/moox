mod access;
mod definition;
mod http;
mod middleware;
pub mod openapi;
mod project;
mod provider;
mod query;
mod registry;
mod spec;

pub use access::{Access, Admission, ClosedAccess};
pub use definition::{
    ApiKind, Column, Definition, EmptyState, Endpoint, FORMAT_VERSION, Field, FieldKind, Filter,
    Include, ListUi, Permission, Resource, Search,
};
pub use openapi::{breaking_changes, document_from as openapi_document};
pub use provider::ApiProvider;
pub use query::{ListQuery, parse_list, parse_show};
pub use registry::{Registry, register};
pub use spec::{ui_document_from as ui_document, ui_schema};

pub fn resource_path(api: ApiKind, area: &str, resource: &str) -> String {
    let prefix = match api {
        ApiKind::Admin => "/api/admin/v1",
        ApiKind::Website => "/api/web/v1",
        ApiKind::Block => "/api/blocks",
    };
    if resource == area {
        format!("{prefix}/{area}")
    } else {
        format!("{prefix}/{area}/{resource}")
    }
}
