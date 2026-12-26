use serde_json::{Value, json};

use crate::definition::{ApiKind, Definition};
use crate::registry;

pub fn ui_schema() -> Value {
    serde_json::from_str(include_str!("../schema/admin-ui-v1.json")).expect("admin UI schema")
}

pub fn ui_document() -> Value {
    ui_document_from(&registry::registered())
}

pub fn ui_document_from(definitions: &[Definition]) -> Value {
    json!({
        "format_version": crate::FORMAT_VERSION,
        "areas": definitions.iter().map(|definition| {
            json!({
                "name": definition.area,
                "resources": definition.resources.iter().filter(|resource| resource.api == ApiKind::Admin).map(|resource| {
                    json!({
                        "name": resource.name,
                        "list": {
                            "title": resource.list_ui.title,
                            "description": resource.list_ui.description,
                            "actions": resource.list_ui.actions,
                            "search": resource.list_ui.search,
                            "filters": resource.list_ui.filters,
                            "views": resource.list_ui.views,
                            "columns": resource.list_ui.columns.iter().map(|column| {
                                json!({ "field": column.field, "label": column.label })
                            }).collect::<Vec<_>>(),
                            "row_actions": resource.list_ui.row_actions,
                            "pagination": resource.list_ui.pagination,
                            "empty": {
                                "title": resource.list_ui.empty.title,
                                "description": resource.list_ui.empty.description
                            }
                        }
                    })
                }).collect::<Vec<_>>()
            })
        }).collect::<Vec<_>>()
    })
}

pub fn validate_ui(document: &Value) -> laravel::Result<()> {
    let schema = ui_schema();
    let compiled = jsonschema::validator_for(&schema)
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    if compiled.is_valid(document) {
        Ok(())
    } else {
        Err(laravel::Error::msg("UI specification is invalid"))
    }
}
