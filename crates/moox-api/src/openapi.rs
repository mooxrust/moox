use serde_json::{Value, json};

use crate::definition::{Definition, FieldKind};
use crate::resource_path;

pub fn document_from(definitions: &[Definition]) -> Value {
    let mut paths = serde_json::Map::new();
    paths.insert(
        "/api/admin/v1/openapi.json".into(),
        json!({
            "get": operation("Show the OpenAPI specification", "admin", "admin", false)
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
            "get": schema_operation("Show the UI specification schema", json_schema_document())
        }),
    );
    paths.insert(
        "/api/admin/v1/docs".into(),
        json!({
            "get": operation("Show the Scalar API documentation", "admin", "admin", false)
        }),
    );
    for definition in definitions {
        for resource in &definition.resources {
            let path = resource_path(resource.api, definition.area, resource.name);
            let mut collection = json!({
                "get": list_operation(definitions, definition.area, resource)
            });
            if resource.can_write() {
                collection["post"] = create_operation(definitions, definition.area, resource);
            }
            paths.insert(path.clone(), collection);
            let mut record = json!({
                "get": show_operation(definitions, definition.area, resource)
            });
            if resource.can_write() {
                record["patch"] = update_operation(definitions, definition.area, resource);
                record["put"] = update_operation(definitions, definition.area, resource);
                record["delete"] = delete_operation(resource);
            }
            paths.insert(format!("{path}/{{id}}"), record);
        }
        for endpoint in &definition.endpoints {
            paths.insert(
                endpoint.path.to_owned(),
                json!({
                    "get": operation(
                        endpoint.name,
                        endpoint.api.as_str(),
                        endpoint.permission.as_str(),
                        endpoint.preview
                    )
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
        "paths": paths,
        "components": {
            "schemas": {
                "Error": error_schema(),
                "ValidationError": validation_error_schema()
            }
        }
    })
}

fn operation(summary: &str, api: &str, permission: &str, preview: bool) -> Value {
    let mut operation = json!({
        "summary": summary,
        "x-moox-api": api,
        "x-moox-permission": permission,
        "responses": {
            "200": { "description": "OK" },
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "405": error_response("Method not allowed"),
            "429": error_response("Too many requests")
        }
    });
    if preview {
        operation["x-moox-preview"] = json!(true);
    }
    operation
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
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "405": error_response("Method not allowed"),
            "429": error_response("Too many requests")
        }
    })
}

fn json_schema_document() -> Value {
    json!({
        "type": "object",
        "description": "JSON Schema document",
        "additionalProperties": true
    })
}

fn error_schema() -> Value {
    json!({
        "type": "object",
        "required": ["message"],
        "properties": {
            "message": { "type": "string" }
        }
    })
}

fn validation_error_schema() -> Value {
    json!({
        "type": "object",
        "required": ["message", "errors"],
        "properties": {
            "message": { "type": "string" },
            "errors": {
                "type": "object",
                "additionalProperties": {
                    "type": "array",
                    "items": { "type": "string" }
                }
            }
        }
    })
}

fn error_response(description: &str) -> Value {
    json!({
        "description": description,
        "content": {
            "application/json": {
                "schema": { "$ref": "#/components/schemas/Error" }
            }
        }
    })
}

fn validation_error_response() -> Value {
    json!({
        "description": "Invalid input",
        "content": {
            "application/json": {
                "schema": { "$ref": "#/components/schemas/ValidationError" }
            }
        }
    })
}

fn list_operation(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    let mut operation = json!({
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
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "405": error_response("Method not allowed"),
            "422": validation_error_response(),
            "429": error_response("Too many requests")
        }
    });
    if resource.preview {
        operation["x-moox-preview"] = json!(true);
    }
    operation
}

fn create_operation(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    let mut operation = json!({
        "summary": format!("Create {area} {}", resource.name),
        "x-moox-api": resource.api.as_str(),
        "x-moox-permission": resource.permission.as_str(),
        "requestBody": write_body(resource, true),
        "responses": {
            "201": {
                "description": "Created",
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
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "405": error_response("Method not allowed"),
            "422": validation_error_response(),
            "429": error_response("Too many requests")
        }
    });
    if resource.preview {
        operation["x-moox-preview"] = json!(true);
    }
    operation
}

fn update_operation(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    let mut operation = json!({
        "summary": format!("Update {area} {}", resource.name),
        "x-moox-api": resource.api.as_str(),
        "x-moox-permission": resource.permission.as_str(),
        "parameters": [
            { "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }
        ],
        "requestBody": write_body(resource, false),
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
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "404": error_response("Not found"),
            "405": error_response("Method not allowed"),
            "422": validation_error_response(),
            "429": error_response("Too many requests")
        }
    });
    if resource.preview {
        operation["x-moox-preview"] = json!(true);
    }
    operation
}

fn delete_operation(resource: &crate::definition::Resource) -> Value {
    let mut operation = json!({
        "summary": format!("Delete {}", resource.name),
        "x-moox-api": resource.api.as_str(),
        "x-moox-permission": resource.permission.as_str(),
        "parameters": [
            { "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }
        ],
        "responses": {
            "204": { "description": "No content" },
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "404": error_response("Not found"),
            "405": error_response("Method not allowed"),
            "429": error_response("Too many requests")
        }
    });
    if resource.preview {
        operation["x-moox-preview"] = json!(true);
    }
    operation
}

fn write_body(resource: &crate::definition::Resource, creating: bool) -> Value {
    json!({
        "required": true,
        "content": {
            "application/json": {
                "schema": {
                    "type": "object",
                    "required": ["data"],
                    "properties": {
                        "data": write_schema(resource, creating)
                    }
                }
            }
        }
    })
}

fn write_schema(resource: &crate::definition::Resource, creating: bool) -> Value {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();
    for field in resource.writable_fields() {
        properties.insert(field.name.to_owned(), field_schema(field));
        if creating && is_required_write(resource, field.name) {
            required.push(field.name);
        }
    }
    json!({
        "type": "object",
        "required": required,
        "properties": properties,
        "additionalProperties": false
    })
}

fn is_required_write(resource: &crate::definition::Resource, name: &str) -> bool {
    resource.form.as_ref().is_some_and(|form| {
        form.field_named(name).is_some_and(|field| {
            field
                .rules
                .iter()
                .any(|rule| matches!(rule, crate::definition::Rule::Required))
        })
    })
}

fn show_operation(
    definitions: &[Definition],
    area: &str,
    resource: &crate::definition::Resource,
) -> Value {
    let mut operation = json!({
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
            "401": error_response("Unauthenticated"),
            "403": error_response("Forbidden"),
            "404": error_response("Not found"),
            "405": error_response("Method not allowed"),
            "422": validation_error_response(),
            "429": error_response("Too many requests")
        }
    });
    if resource.preview {
        operation["x-moox-preview"] = json!(true);
    }
    operation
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
    let (Some(previous_schema), Some(current_schema)) = (
        response_record_schema(previous),
        response_record_schema(current),
    ) else {
        return;
    };
    compare_object_fields(path, "", previous_schema, current_schema, changes);
}

fn compare_object_fields(
    path: &str,
    prefix: &str,
    previous: &Value,
    current: &Value,
    changes: &mut Vec<String>,
) {
    let previous_props = previous
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let current_props = current
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let previous_required = required_names(previous);
    let current_required = required_names(current);
    for (name, previous_schema) in previous_props {
        let field = field_name(prefix, &name);
        let Some(current_schema) = current_props.get(&name) else {
            changes.push(format!("removed field {field} from {path}"));
            continue;
        };
        if field_type(&previous_schema) != field_type(current_schema) {
            changes.push(format!("changed type of field {field} on {path}"));
        }
        if previous_required.iter().any(|item| item == &name)
            && !current_required.iter().any(|item| item == &name)
        {
            changes.push(format!("field {field} on {path} is no longer required"));
        }
        if let (Some(previous_nested), Some(current_nested)) = (
            nested_object(&previous_schema),
            nested_object(current_schema),
        ) {
            compare_object_fields(path, &field, previous_nested, current_nested, changes);
        }
    }
}

fn compare_parameters(path: &str, previous: &Value, current: &Value, changes: &mut Vec<String>) {
    let previous_params = parameters(previous);
    let current_params = parameters(current);
    for previous_param in &previous_params {
        let Some(name) = previous_param.get("name").and_then(Value::as_str) else {
            continue;
        };
        if !current_params
            .iter()
            .any(|parameter| parameter.get("name").and_then(Value::as_str) == Some(name))
        {
            changes.push(format!("removed parameter {name} from {path}"));
        }
    }
    for current_param in &current_params {
        if current_param.get("required").and_then(Value::as_bool) != Some(true) {
            continue;
        }
        let Some(name) = current_param.get("name").and_then(Value::as_str) else {
            continue;
        };
        let previously_required = previous_params.iter().any(|parameter| {
            parameter.get("name").and_then(Value::as_str) == Some(name)
                && parameter.get("required").and_then(Value::as_bool) == Some(true)
        });
        if !previously_required {
            changes.push(format!("added required parameter {name} to {path}"));
        }
    }
}

fn response_record_schema(item: &Value) -> Option<&Value> {
    item.pointer("/get/responses/200/content/application~1json/schema/properties/data/items")
        .or_else(|| {
            item.pointer("/get/responses/200/content/application~1json/schema/properties/data")
        })
}

fn nested_object(schema: &Value) -> Option<&Value> {
    if schema.get("properties").is_some() {
        return Some(schema);
    }
    schema
        .get("items")
        .filter(|items| items.get("properties").is_some())
}

fn required_names(schema: &Value) -> Vec<String> {
    schema
        .get("required")
        .and_then(Value::as_array)
        .map(|names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn field_name(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}.{name}")
    }
}

fn field_type(schema: &Value) -> String {
    schema
        .get("type")
        .map(Value::to_string)
        .unwrap_or_else(|| schema.to_string())
}

fn parameters(item: &Value) -> Vec<Value> {
    item.pointer("/get/parameters")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}
