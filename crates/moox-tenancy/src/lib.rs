mod audit;
mod cache;
mod commands;
mod config;
mod context;
mod database;
mod http;
mod id;
mod impersonation;
mod install;
mod jobs;
mod middleware;
mod provider;
mod rls;
mod schedule;
mod store;
mod tables;
mod users;

pub use cache::cache_key;
pub use config::{Mode, Settings};
pub use context::{
    Snapshot, State, bind_current, current, enter, enter_central, enter_from_context, leave,
    require, restore, snapshot, within_tenant,
};
pub use id::TenantId;
pub use jobs::{TouchTenant, bind_tenant, dispatch_touch, enter_failed, leave_failed};
pub use provider::TenancyProvider;
pub use schedule::for_each_tenant;
pub use store::{Tenant, create_tenant, delete_tenant, list_tenants, set_tenant_down};
pub use tables::{register_table, registered_tables};

pub async fn find_tenant(id: &str) -> laravel::Result<Option<Tenant>> {
    store::find(&TenantId::parse(id)?).await
}

pub async fn store_find_for_test(id: &str) -> laravel::Result<Option<Tenant>> {
    find_tenant(id).await
}
pub use users::disable_user;
pub use users::{User, Users};

pub async fn users_create_for_test(tenant_id: &str, email: &str) -> laravel::Result<User> {
    users::create_tenant_user(tenant_id, "Test", email, "secret-password").await
}

laravel::db::migrations!(pub fn migrations = "database/migrations");
