use std::sync::{Arc, Mutex};

use laravel::container::Registrar;

use crate::definition::Definition;

#[derive(Default)]
struct Store {
    definitions: Vec<Definition>,
    duplicate_areas: Vec<&'static str>,
}

#[derive(Clone, Default)]
pub struct Registry {
    store: Arc<Mutex<Store>>,
}

impl Registry {
    pub fn add(&self, definition: Definition) {
        let mut store = self
            .store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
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

    pub fn definitions(&self) -> Vec<Definition> {
        self.store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .definitions
            .clone()
    }

    pub fn claimed_paths(&self) -> laravel::Result<Vec<String>> {
        let store = self
            .store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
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
}

pub fn register(app: &mut Registrar, definition: Definition) {
    app.builder::<Registry>().add(definition);
}
