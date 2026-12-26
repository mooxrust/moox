use std::sync::{Mutex, OnceLock};

use crate::definition::Definition;

struct Store {
    definitions: Vec<Definition>,
    duplicate_areas: Vec<&'static str>,
}

fn store() -> &'static Mutex<Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE.get_or_init(|| {
        Mutex::new(Store {
            definitions: Vec::new(),
            duplicate_areas: Vec::new(),
        })
    })
}

pub fn register(definition: Definition) {
    let mut store = store().lock().unwrap_or_else(|poison| poison.into_inner());
    if store
        .definitions
        .iter()
        .any(|item| item.area == definition.area)
    {
        store.duplicate_areas.push(definition.area);
        return;
    }
    store.definitions.push(definition);
}

pub fn registered() -> Vec<Definition> {
    store()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .definitions
        .clone()
}

pub fn reset() {
    let mut store = store().lock().unwrap_or_else(|poison| poison.into_inner());
    store.definitions.clear();
    store.duplicate_areas.clear();
}

pub fn claimed_paths() -> laravel::Result<Vec<String>> {
    let store = store().lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(area) = store.duplicate_areas.first() {
        return Err(laravel::Error::msg(format!(
            "two crates claim the same API area {area}"
        )));
    }
    let mut paths = Vec::new();
    for definition in &store.definitions {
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
