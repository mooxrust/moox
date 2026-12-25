use crate::context::{self, State};

pub fn cache_key(key: &str) -> String {
    match context::state() {
        State::Tenant => match context::current() {
            Some(id) => format!("tenant:{}:{key}", id.as_str()),
            None => format!("tenant:missing:{key}"),
        },
        State::Central => format!("central:{key}"),
        State::Outside => format!("outside:{key}"),
    }
}
