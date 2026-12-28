use serde_json::Value;

/// Removes NUL bytes, the only received data that Postgres can store neither in TEXT nor in JSONB.
pub(crate) fn strip(value: &mut Value) {
    match value {
        Value::String(text) => text.retain(|character| character != '\0'),
        Value::Array(items) => items.iter_mut().for_each(strip),
        Value::Object(fields) => {
            if fields.keys().any(|key| key.contains('\0')) {
                *fields = std::mem::take(fields)
                    .into_iter()
                    .map(|(key, value)| (key.replace('\0', ""), value))
                    .collect();
            }
            fields.values_mut().for_each(strip);
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn removes_only_nul_bytes() {
        let mut value = json!({"a\u{0}": ["b\u{0}c", {"d": "\u{0}"}], "n": 1, "e": null});
        super::strip(&mut value);
        assert_eq!(value, json!({"a": ["bc", {"d": ""}], "n": 1, "e": null}));
    }
}
