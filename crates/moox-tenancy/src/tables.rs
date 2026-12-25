use std::sync::{Mutex, OnceLock, PoisonError};

static TABLES: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

fn tables() -> &'static Mutex<Vec<String>> {
    TABLES.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn register_table(name: impl Into<String>) {
    let name = name.into();
    let mut tables = tables().lock().unwrap_or_else(PoisonError::into_inner);
    if !tables.iter().any(|existing| existing == &name) {
        tables.push(name);
    }
}

pub fn registered_tables() -> Vec<String> {
    tables()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

pub fn register_defaults() {
    for name in [
        "users",
        "posts",
        "tags",
        "post_tag",
        "moox_tenancy_activity",
    ] {
        register_table(name);
    }
}
