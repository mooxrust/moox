use serde_json::{Value, json};

use crate::definition::{ApiKind, Definition, FormDefault, FormField, Rule};

pub fn ui_schema() -> Value {
    serde_json::from_str(include_str!("../schema/admin-ui-v1.json")).expect("admin UI schema")
}

pub fn ui_document_from(definitions: &[Definition]) -> Value {
    json!({
        "format_version": crate::FORMAT_VERSION,
        "areas": definitions.iter().map(|definition| {
            json!({
                "name": definition.area,
                "resources": definition.resources.iter().filter(|resource| resource.api == ApiKind::Admin).map(|resource| {
                    let mut item = json!({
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
                    });
                    if let Some(form) = &resource.form {
                        item["form"] = json!({
                            "title": form.title,
                            "back": form.back,
                            "groups": form.groups.iter().map(|group| {
                                json!({
                                    "title": group.title,
                                    "fields": group.fields.iter().map(form_field_json).collect::<Vec<_>>()
                                })
                            }).collect::<Vec<_>>(),
                            "save": form.save,
                            "cancel": form.cancel
                        });
                    }
                    item
                }).collect::<Vec<_>>()
            })
        }).collect::<Vec<_>>()
    })
}

fn form_field_json(field: &FormField) -> Value {
    let mut item = json!({
        "field": field.field,
        "type": field.kind.as_str(),
        "label": field.label,
        "help": field.help,
        "rules": field.rules.iter().filter(|rule| rule.browser_checkable()).map(rule_json).collect::<Vec<_>>()
    });
    if let Some(default) = &field.default {
        item["default"] = default_json(default);
    }
    item
}

fn rule_json(rule: &Rule) -> Value {
    match rule {
        Rule::Required => json!({ "name": "required" }),
        Rule::MaxLength(max) => json!({ "name": "max_length", "value": max }),
        Rule::Unique => json!({ "name": "unique" }),
    }
}

fn default_json(default: &FormDefault) -> Value {
    match default {
        FormDefault::Null => Value::Null,
        FormDefault::String(value) => json!(value),
        FormDefault::Integer(value) => json!(value),
        FormDefault::Bool(value) => json!(value),
    }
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
