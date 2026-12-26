use serde_json::{Value, json};

use crate::definition::{Definition, FieldKind};
use crate::registry;
use crate::resource_path;

pub fn document() -> Value {
    document_from(&registry::registered())
}

pub fn document_from(definitions: &[Definition]) -> Value {
    let mut paths = serde_json::Map::new();
    paths.insert(
        "/api/admin/v1/openapi.json".into(),
        json!({
            "get": operation("Show the OpenAPI specification", "admin", "admin")
        }),
    );
    paths.insert(
        "/api/admin/v1/ui".into(),
        json!({
            "get": schema_operation("Show the UI specification", crate::ui_schema())
        }),
    );
    paths.insert(
        "/api/admin/v1/ui-schema".into(),
        json!({
            "get": schema_operation("Show the UI specification schema", crate::ui_schema())
        }),
    );
    paths.insert(
        "/api/admin/v1/docs".into(),
        json!({
            "get": operation("Show the Scalar API documentation", "admin", "admin")
        }),
    );
    for definition in definitions {
        for resource in &definition.resources {
            let path = resource_path(resource.api, definition.area, resource.name);
            paths.insert(
                path.clone(),
                json!({
                    "get": list_operation(definitions, definition.area, resource)
                }),
            );
            paths.insert(
                format!("{path}/{{id}}"),
                json!({
                    "get": show_operation(definitions, definition.area, resource)
                }),
            );
        }
        for endpoint in &definition.endpoints {
            paths.insert(
                endpoint.path.to_owned(),
                json!({
                    "get": operation(endpoint.name, endpoint.api.as_str(), endpoint.permission.as_str())
                }),
            );
        }
    }
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Moox API",
            "version": "1.0.0"
        },
        "paths": paths
    })
}

fn operation(summary: &str, api: &str, permission: &str) -> Value {
    json!({
        "summary": summary,
        "x-moox-api": api,
        "x-moox-permission": permission,
        "responses": {
            "200": { "description": "OK" },
            "401": { "description": "Unauthenticated" },
            "403": { "description": "Forbidden" }
        }
    })
}

fn schema_operation(summary: &str, schema: Value) -> Value {
    json!({
        "summary": summary,
        "x-moox-api": "admin",
        "x-moox-permission": "admin",
        "responses": {
            "200": {
                "description": "OK",
                "content": {
                    "application/json": {
                        "schema": schema
                    }
                }
            },
            "401": { "description": "Unauthenticated" },
            "403": { "description": "Forbidden" }
        }
    })
}

fn list_operation(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    json!({
        "summary": format!("List {area} {}", resource.name),
        "x-moox-api": resource.api.as_str(),
        "x-moox-permission": resource.permission.as_str(),
        "parameters": list_parameters(resource),
        "responses": {
            "200": {
                "description": "OK",
                "content": {
                    "application/json": {
                        "schema": list_schema(definitions, area, resource)
                    }
                }
            },
            "401": { "description": "Unauthenticated" },
            "403": { "description": "Forbidden" },
            "422": { "description": "Invalid query" }
        }
    })
}

fn show_operation(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    json!({
        "summary": format!("Show {area} {}", resource.name),
        "x-moox-api": resource.api.as_str(),
        "x-moox-permission": resource.permission.as_str(),
        "parameters": [
            { "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } },
            { "name": "include", "in": "query", "schema": { "type": "string" } }
        ],
        "responses": {
            "200": {
                "description": "OK",
                "content": {
                    "application/json": {
                        "schema": {
                            "type": "object",
                            "required": ["data"],
                            "properties": {
                                "data": record_schema(definitions, area, resource)
                            }
                        }
                    }
                }
            },
            "401": { "description": "Unauthenticated" },
            "403": { "description": "Forbidden" },
            "404": { "description": "Not found" }
        }
    })
}

fn list_schema(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    json!({
        "type": "object",
        "required": ["data", "meta"],
        "properties": {
            "data": {
                "type": "array",
                "items": record_schema(definitions, area, resource)
            },
            "meta": {
                "type": "object",
                "required": ["current_page", "last_page", "per_page", "total"],
                "properties": {
                    "current_page": { "type": "integer" },
                    "last_page": { "type": "integer" },
                    "per_page": { "type": "integer" },
                    "total": { "type": "integer" }
                }
            }
        }
    })
}

fn list_parameters(resource: &crate::definition::Resource) -> Vec<Value> {
    let mut parameters = vec![
        json!({ "name": "page", "in": "query", "schema": { "type": "integer" } }),
        json!({ "name": "per_page", "in": "query", "schema": { "type": "integer" } }),
        json!({ "name": "sort", "in": "query", "schema": { "type": "string" } }),
        json!({ "name": "include", "in": "query", "schema": { "type": "string" } }),
    ];
    for filter in &resource.filters {
        parameters.push(json!({
            "name": format!("filter[{}]", filter.name),
            "in": "query",
            "schema": { "type": "string" }
        }));
    }
    if !resource.search.fields.is_empty() {
        parameters.push(json!({
            "name": "filter[search]",
            "in": "query",
            "schema": { "type": "string" }
        }));
    }
    parameters
}

fn record_schema(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    let mut properties = serde_json::Map::new();
    for field in resource.visible_fields() {
        properties.insert(field.name.to_owned(), field_schema(field));
    }
    for include in &resource.includes {
        properties.insert(
            include.name.to_owned(),
            json!({
                "type": "array",
                "items": include_schema(definitions, area, include.name)
            }),
        );
    }
    json!({
        "type": "object",
        "required": required_fields(resource),
        "properties": properties
    })
}

fn include_schema(definitions: &[Definition], area: &str, name: &str) -> Value {
    let Some(resource) = definitions
        .iter()
        .find(|definition| definition.area == area)
        .and_then(|definition| {
            definition
                .resources
                .iter()
                .find(|resource| resource.name == name)
        })
    else {
        return json!({ "type": "object" });
    };
    let mut properties = serde_json::Map::new();
    for field in resource.visible_fields() {
        properties.insert(field.name.to_owned(), field_schema(field));
    }
    json!({
        "type": "object",
        "required": required_fields(resource),
        "properties": properties
    })
}

fn required_fields(resource: &crate::definition::Resource) -> Vec<&'static str> {
    resource
        .visible_fields()
        .filter(|field| !field.nullable)
        .map(|field| field.name)
        .collect()
}

fn field_schema(field: &crate::definition::Field) -> Value {
    let kind = openapi_type(field.kind);
    if field.nullable {
        json!({ "type": [kind, "null"] })
    } else {
        json!({ "type": kind })
    }
}

fn openapi_type(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Integer => "integer",
        FieldKind::String | FieldKind::Timestamp => "string",
    }
}

pub fn breaking_changes(previous: &Value, current: &Value) -> Vec<String> {
    let mut changes = Vec::new();
    let previous_paths = previous.get("paths").and_then(Value::as_object);
    let current_paths = current.get("paths").and_then(Value::as_object);
    let (Some(previous_paths), Some(current_paths)) = (previous_paths, current_paths) else {
        changes.push("OpenAPI paths are missing".into());
        return changes;
    };
    for (path, previous_item) in previous_paths {
        let Some(current_item) = current_paths.get(path) else {
            changes.push(format!("removed path {path}"));
            continue;
        };
        compare_fields(path, previous_item, current_item, &mut changes);
        compare_parameters(path, previous_item, current_item, &mut changes);
    }
    changes
}

fn compare_fields(path: &str, previous: &Value, current: &Value, changes: &mut Vec<String>) {
    let previous_props = record_properties(previous);
    let current_props = record_properties(current);
    for (name, previous_schema) in previous_props {
        let Some(current_schema) = current_props.get(&name) else {
            changes.push(format!("removed field {name} from {path}"));
            continue;
        };
        if field_type(&previous_schema) != field_type(current_schema) {
            changes.push(format!("changed type of field {name} on {path}"));
        }
    }
}

fn compare_parameters(path: &str, previous: &Value, current: &Value, changes: &mut Vec<String>) {
    let previous_params = parameter_names(previous);
    let current_params = parameter_names(current);
    for name in previous_params {
        if !current_params.iter().any(|item| item == &name) {
            changes.push(format!("removed parameter {name} from {path}"));
        }
    }
}

fn record_properties(item: &Value) -> serde_json::Map<String, Value> {
    item.pointer(
        "/get/responses/200/content/application~1json/schema/properties/data/items/properties",
    )
    .or_else(|| {
        item.pointer(
            "/get/responses/200/content/application~1json/schema/properties/data/properties",
        )
    })
    .and_then(Value::as_object)
    .cloned()
    .unwrap_or_default()
}

fn field_type(schema: &Value) -> String {
    schema
        .get("type")
        .map(Value::to_string)
        .unwrap_or_else(|| schema.to_string())
}

fn parameter_names(item: &Value) -> Vec<String> {
    item.pointer("/get/parameters")
        .and_then(Value::as_array)
        .map(|parameters| {
            parameters
                .iter()
                .filter_map(|parameter| parameter.get("name").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
