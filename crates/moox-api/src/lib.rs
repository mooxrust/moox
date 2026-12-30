mod access;
mod definition;
pub mod docs;
mod http;
mod middleware;
pub mod openapi;
mod project;
mod provider;
mod query;
mod registry;
mod spec;
mod write;

pub use access::{Access, Admission, ClosedAccess};
pub use definition::{
    ApiKind, Column, CreateHandler, Definition, DeleteHandler, EmptyState, Endpoint,
    FORMAT_VERSION, Field, FieldKind, Filter, FormDefault, FormField, FormFieldType, FormGroup,
    FormUi, Include, ListUi, Permission, Resource, Rule, Search, UniqueHandler, UpdateHandler,
};
pub use openapi::{breaking_changes, document_from as openapi_document};
pub use provider::ApiProvider;
pub use query::{ListQuery, parse_list, parse_show};
pub use registry::{Registry, register};
pub use spec::{ui_document_from as ui_document, ui_schema};
pub use write::parse_write;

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
