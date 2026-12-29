mod api;
mod config;
pub mod jobs;
mod provider;
pub mod sources;
mod statistics;
mod status;
mod store;

pub use config::{Role, Settings, register_role, testing};
pub use provider::DatioCoreProvider;
pub use sources::{SourceDriver, register_source};
pub use status::{dashboard, source};
pub use store::{register_sources, upsert_definition};
