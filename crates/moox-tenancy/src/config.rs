use laravel::config::Section;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Shared,
    Database,
}

impl Mode {
    pub fn parse(value: &str) -> laravel::Result<Self> {
        match value {
            "shared" => Ok(Self::Shared),
            "database" => Ok(Self::Database),
            _ => Err(laravel::Error::msg(
                "MOOX_TENANCY_MODE must be shared or database",
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Database => "database",
        }
    }
}

#[derive(Debug, Clone, Section)]
pub struct Settings {
    #[env("MOOX_TENANCY_MODE", default = "shared")]
    pub mode: String,
    #[env("MOOX_TENANCY_CENTRAL_HOST", default = "")]
    pub central_host: String,
    #[env("MOOX_TENANCY_IMPERSONATION_MINUTES", default = 15)]
    pub impersonation_minutes: u32,
    #[env("MOOX_TENANCY_SUPER_ADMIN_EMAIL", default = "")]
    pub super_admin_email: String,
    #[env("MOOX_TENANCY_SUPER_ADMIN_PASSWORD", default = "")]
    pub super_admin_password: String,
    #[env("MOOX_TENANCY_SUPER_ADMIN_NAME", default = "Super Admin")]
    pub super_admin_name: String,
}

impl Settings {
    pub fn mode(&self) -> laravel::Result<Mode> {
        Mode::parse(self.mode.trim())
    }

    pub fn validate(&self) -> laravel::Result<()> {
        self.mode()?;
        if self.central_host.trim().is_empty() {
            return Err(laravel::Error::msg("MOOX_TENANCY_CENTRAL_HOST is required"));
        }
        if self.impersonation_minutes == 0 {
            return Err(laravel::Error::msg(
                "MOOX_TENANCY_IMPERSONATION_MINUTES must be at least 1",
            ));
        }
        Ok(())
    }
}

pub fn settings() -> Settings {
    laravel::config().section::<Settings>().clone()
}
