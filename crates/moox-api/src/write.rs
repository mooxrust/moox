use laravel::http::Request;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::definition::{FieldKind, FormDefault, FormField, Resource, Rule};

pub fn parse_write(
    resource: &Resource,
    request: &Request,
    creating: bool,
) -> laravel::Result<Map<String, Value>> {
    if !resource.can_write() {
        return Err(laravel::abort(405));
    }
    let body: Value = request.json()?;
    let object = write_object(&body)?;
    reject_unknown(resource, object)?;
    let mut input = object.clone();
    apply_defaults(resource, &mut input, creating);
    validate_input(resource, &input, creating)?;
    Ok(input)
}

fn write_object(body: &Value) -> laravel::Result<&Map<String, Value>> {
    let Some(object) = body.as_object() else {
        return Err(invalid("data", "The write body must be an object."));
    };
    if object.len() != 1 || !object.contains_key("data") {
        return Err(invalid(
            "data",
            "The write body must contain only the data object.",
        ));
    }
    object
        .get("data")
        .and_then(Value::as_object)
        .ok_or_else(|| invalid("data", "The data value must be an object."))
}

fn reject_unknown(resource: &Resource, object: &Map<String, Value>) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    for name in object.keys() {
        if !resource.allows_write(name) {
            errors.add(name, "This field is not writable.");
        }
    }
    finish(errors)
}

fn apply_defaults(resource: &Resource, input: &mut Map<String, Value>, creating: bool) {
    if !creating {
        return;
    }
    let Some(form) = &resource.form else {
        return;
    };
    for field in resource.writable_fields() {
        if input.contains_key(field.name) {
            continue;
        }
        if let Some(form_field) = form.field_named(field.name)
            && let Some(default) = &form_field.default
        {
            input.insert(field.name.to_owned(), default_value(default));
        }
    }
}

fn default_value(default: &FormDefault) -> Value {
    match default {
        FormDefault::Null => Value::Null,
        FormDefault::String(value) => Value::String((*value).to_owned()),
        FormDefault::Integer(value) => Value::from(*value),
        FormDefault::Bool(value) => Value::Bool(*value),
    }
}

fn validate_input(
    resource: &Resource,
    input: &Map<String, Value>,
    creating: bool,
) -> laravel::Result<()> {
    let Some(form) = &resource.form else {
        return Err(laravel::abort(405));
    };
    let mut errors = InvalidInput::new();
    for field in resource.writable_fields() {
        let form_field = form.field_named(field.name);
        match input.get(field.name) {
            None => {
                if creating && is_required(form_field) {
                    errors.add(field.name, "This field is required.");
                }
            }
            Some(value) if value.is_null() => {
                if is_required(form_field) {
                    errors.add(field.name, "This field is required.");
                } else if !field.nullable {
                    errors.add(field.name, "This field cannot be null.");
                }
            }
            Some(value) => {
                if !matches_kind(field.kind, value) {
                    errors.add(field.name, kind_message(field.kind));
                    continue;
                }
                if let Some(form_field) = form_field {
                    for rule in &form_field.rules {
                        if let Some(message) = rule_error(*rule, value) {
                            errors.add(field.name, message);
                        }
                    }
                }
            }
        }
    }
    finish(errors)
}

fn is_required(field: Option<&FormField>) -> bool {
    field.is_some_and(|item| item.rules.iter().any(|rule| matches!(rule, Rule::Required)))
}

fn matches_kind(kind: FieldKind, value: &Value) -> bool {
    match kind {
        FieldKind::Integer => value.as_i64().is_some() || value.as_u64().is_some(),
        FieldKind::String => value.as_str().is_some(),
        FieldKind::Timestamp => value
            .as_str()
            .is_some_and(|text| text.parse::<Timestamp>().is_ok()),
    }
}

fn kind_message(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Integer => "This field must be an integer.",
        FieldKind::String => "This field must be a string.",
        FieldKind::Timestamp => "This field must be a timestamp.",
    }
}

fn rule_error(rule: Rule, value: &Value) -> Option<&'static str> {
    match rule {
        Rule::Required => {
            if value.as_str().is_some_and(str::is_empty) {
                Some("This field is required.")
            } else {
                None
            }
        }
        Rule::MaxLength(max) => {
            if value
                .as_str()
                .is_some_and(|text| text.chars().count() as u64 > max)
            {
                Some("This field is too long.")
            } else {
                None
            }
        }
        Rule::Unique => None,
    }
}

fn finish(errors: InvalidInput) -> laravel::Result<()> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.into())
    }
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    InvalidInput::new().with(field, message).into()
}
