use laravel::config::{Config, Section};
use serde::{Deserialize, Serialize};

pub fn testing(config: &mut Config, _: &laravel::config::Env) {
    if config.app.env == laravel::config::app::Environment::Testing {
        let database = &mut config.database;
        if let Some(connection) = database.connections.get_mut(&database.default) {
            *connection = connection.clone().initialize(
                "SELECT set_config('search_path', current_setting('search_path') || ', datio', false)"
            );
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Worker,
    Central,
    Api,
    Web,
}

impl Role {
    pub fn key(self) -> &'static str {
        match self {
            Self::Worker => "worker",
            Self::Central => "central",
            Self::Api => "api",
            Self::Web => "web",
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct Roles(pub Vec<Role>);

pub fn register_role(config: &mut Config, role: Role) {
    if config.get::<Roles>().is_none() {
        config.set(Roles::default());
    }
    let roles = &mut config.section_mut::<Roles>().0;
    if !roles.contains(&role) {
        roles.push(role);
    }
}

#[derive(Clone, Section)]
pub struct Settings {
    #[env("DATIO_PLATFORM_ID", default = "")]
    pub platform_id: String,
    #[env("DATIO_PLATFORM_NAME", default = "Datio")]
    pub name: String,
    #[env("DATIO_PLATFORM_ROLES", separator = ",")]
    pub roles: Vec<String>,
    #[env("DATIO_CORE_TOKEN", default = "")]
    pub token: String,
    #[env("DATIO_STATUS_STALE_SECONDS", default = 900)]
    pub stale_seconds: u32,
}

impl Settings {
    pub fn validate(&self, config: &Config) -> laravel::Result<()> {
        let id = uuid::Uuid::parse_str(&self.platform_id)
            .map_err(|_| laravel::Error::msg("DATIO_PLATFORM_ID must be a persistent UUID"))?;
        if id.is_nil()
            || self.name.trim().is_empty()
            || self.roles.is_empty()
            || self.stale_seconds == 0
        {
            return Err(laravel::Error::msg(
                "Invalid Datio platform identity or status settings",
            ));
        }
        let available = config.get::<Roles>().cloned().unwrap_or_default();
        let mut seen = std::collections::BTreeSet::new();
        for role in &self.roles {
            if !available.0.iter().any(|available| available.key() == role) || !seen.insert(role) {
                return Err(laravel::Error::msg(format!(
                    "Datio role {role} is not registered or is duplicated"
                )));
            }
        }
        Ok(())
    }

    pub fn is_worker(&self) -> bool {
        self.roles.iter().any(|role| role == "worker")
    }
}
