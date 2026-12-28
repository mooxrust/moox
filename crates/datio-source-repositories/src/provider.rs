use laravel::config::{Config, Env, Section};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

#[derive(Clone, Section)]
pub struct Settings {
    #[env("REPOSITORIES_ENABLED", default = true)]
    pub enabled: bool,
}

pub struct RepositoriesProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

impl ServiceProvider for RepositoriesProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        crate::status::register(config);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
    }

    async fn boot(&self, _: &Container) -> laravel::Result<()> {
        Ok(())
    }
}

pub fn testing(config: &mut Config, _: &Env) {
    let db = &mut config.database;
    if let Some(connection) = db.connections.get_mut(&db.default) {
        *connection = connection
            .clone()
            .initialize("SET search_path TO public,repositories");
    }
}
