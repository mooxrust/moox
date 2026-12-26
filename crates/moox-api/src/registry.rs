use std::sync::{Mutex, OnceLock};

use crate::definition::Definition;

fn store() -> &'static Mutex<Vec<Definition>> {
    static STORE: OnceLock<Mutex<Vec<Definition>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn register(definition: Definition) {
    let mut definitions = store().lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(existing) = definitions
        .iter_mut()
        .find(|item| item.area == definition.area)
    {
        *existing = definition;
        return;
    }
    definitions.push(definition);
}

pub fn registered() -> Vec<Definition> {
    store()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone()
}

pub fn claimed_paths() -> laravel::Result<Vec<String>> {
    let mut paths = Vec::new();
    for definition in registered() {
        if definition.format_version != crate::FORMAT_VERSION {
            return Err(laravel::Error::msg(format!(
                "definition {} uses format version {}, expected {}",
                definition.area,
                definition.format_version,
                crate::FORMAT_VERSION
            )));
        }
        definition.validate()?;
        for resource in &definition.resources {
            let path = crate::resource_path(resource.api, definition.area, resource.name);
            if paths.iter().any(|existing| existing == &path) {
                return Err(laravel::Error::msg(format!(
                    "two crates claim the same API path {path}"
                )));
            }
            paths.push(path.clone());
            paths.push(format!("{path}/{{id}}"));
        }
        for endpoint in &definition.endpoints {
            if paths.iter().any(|existing| existing == endpoint.path) {
                return Err(laravel::Error::msg(format!(
                    "two crates claim the same API path {}",
                    endpoint.path
                )));
            }
            paths.push(endpoint.path.to_owned());
        }
    }
    Ok(paths)
}
