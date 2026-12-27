use serde_json::{Map, Value, json};

use crate::definition::{Definition, Resource};

pub fn project_list(
    definitions: &[Definition],
    area: &str,
    resource: &Resource,
    body: Value,
) -> laravel::Result<Value> {
    let object = body
        .as_object()
        .ok_or_else(|| laravel::Error::msg("list response must be an object"))?;
    let data = object
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| laravel::Error::msg("list response must contain data"))?;
    let meta = object
        .get("meta")
        .and_then(Value::as_object)
        .ok_or_else(|| laravel::Error::msg("list response must contain meta"))?;
    let mut projected = Vec::with_capacity(data.len());
    for item in data {
        projected.push(project_record(definitions, area, resource, item)?);
    }
    Ok(json!({
        "data": projected,
        "meta": {
            "current_page": required_meta(meta, "current_page")?,
            "last_page": required_meta(meta, "last_page")?,
            "per_page": required_meta(meta, "per_page")?,
            "total": required_meta(meta, "total")?
        }
    }))
}

pub fn project_show(
    definitions: &[Definition],
    area: &str,
    resource: &Resource,
    body: Value,
) -> laravel::Result<Value> {
    let object = body
        .as_object()
        .ok_or_else(|| laravel::Error::msg("record response must be an object"))?;
    let data = object
        .get("data")
        .ok_or_else(|| laravel::Error::msg("record response must contain data"))?;
    Ok(json!({
        "data": project_record(definitions, area, resource, data)?
    }))
}

fn project_record(
    definitions: &[Definition],
    area: &str,
    resource: &Resource,
    value: &Value,
) -> laravel::Result<Value> {
    let object = value
        .as_object()
        .ok_or_else(|| laravel::Error::msg("record must be an object"))?;
    let mut projected = Map::new();
    for field in resource.visible_fields() {
        if let Some(item) = object.get(field.name) {
            projected.insert(field.name.to_owned(), item.clone());
        }
    }
    for include in &resource.includes {
        let Some(item) = object.get(include.name) else {
            continue;
        };
        let related = related_resource(definitions, area, include.name)
            .ok_or_else(|| laravel::Error::msg("include target is missing"))?;
        projected.insert(include.name.to_owned(), project_include(related, item)?);
    }
    Ok(Value::Object(projected))
}

fn project_include(resource: &Resource, value: &Value) -> laravel::Result<Value> {
    let items = value
        .as_array()
        .ok_or_else(|| laravel::Error::msg("include must be an array"))?;
    let mut projected = Vec::with_capacity(items.len());
    for item in items {
        let object = item
            .as_object()
            .ok_or_else(|| laravel::Error::msg("include record must be an object"))?;
        let mut record = Map::new();
        for field in resource.visible_fields() {
            if let Some(field_value) = object.get(field.name) {
                record.insert(field.name.to_owned(), field_value.clone());
            }
        }
        projected.push(Value::Object(record));
    }
    Ok(Value::Array(projected))
}

fn related_resource<'a>(
    definitions: &'a [Definition],
    area: &str,
    name: &str,
) -> Option<&'a Resource> {
    definitions
        .iter()
        .find(|definition| definition.area == area)
        .and_then(|definition| {
            definition
                .resources
                .iter()
                .find(|resource| resource.name == name)
        })
}

fn required_meta(meta: &Map<String, Value>, key: &str) -> laravel::Result<Value> {
    meta.get(key)
        .cloned()
        .ok_or_else(|| laravel::Error::msg(format!("list response meta is missing {key}")))
}
