mod access;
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
pub use context::{State, bind_current, current, require, state, within_central, within_tenant};
pub use id::TenantId;
pub use jobs::{TouchTenant, bind_tenant, dispatch_touch};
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

pub async fn users_create_admin_for_test(tenant_id: &str, email: &str) -> laravel::Result<User> {
    users::create_tenant_admin(tenant_id, "Admin", email, "secret-password").await
}

pub async fn find_super_admin(id: i64) -> laravel::Result<Option<User>> {
    users::find_super_admin(id).await
}

pub async fn find_super_admin_email(email: &str) -> laravel::Result<Option<User>> {
    users::find_super_admin_email(email).await
}

pub async fn disable_super_admin(id: i64) -> laravel::Result<()> {
    users::disable_super_admin(id).await
}

pub const IMPERSONATING: &str = "moox.impersonating";
pub const IMPERSONATOR: &str = "moox.impersonator";
pub const IMPERSONATION_EXPIRES: &str = "moox.impersonation_expires";
pub const SESSION_HOST: &str = "moox.session_host";

laravel::db::migrations!(pub fn migrations = "database/migrations");
