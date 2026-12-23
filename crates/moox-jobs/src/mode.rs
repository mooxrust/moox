use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Database,
    Redis,
    Sqs,
    Cloud,
    Other,
}

impl Mode {
    pub fn current() -> Self {
        let manager = laravel::queue::manager();
        let connection = manager.default_connection();
        laravel::config()
            .queue
            .connections
            .get(connection)
            .map(|config| Self::from_driver(config.driver()))
            .unwrap_or(Self::Other)
    }

    pub fn from_driver(driver: &str) -> Self {
        match driver {
            "database" => Self::Database,
            "redis" => Self::Redis,
            "sqs" => Self::Sqs,
            "cloud" => Self::Cloud,
            _ => Self::Other,
        }
    }

    pub fn implemented(self) -> bool {
        matches!(self, Self::Database | Self::Redis)
    }

    pub fn driver(self) -> &'static str {
        match self {
            Self::Database => "database",
            Self::Redis => "redis",
            Self::Sqs => "sqs",
            Self::Cloud => "cloud",
            Self::Other => "other",
        }
    }
}
