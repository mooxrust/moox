use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Settings {
    #[env("MOOX_JOBS_QUEUES", separator = ",")]
    pub queues: Vec<String>,
    #[env("MOOX_JOBS_CONCURRENCY", default = 1)]
    pub concurrency: u16,
    #[env("MOOX_JOBS_KEEP_HOURS", default = 24)]
    pub keep_hours: u32,
    #[env("MOOX_JOBS_TICK_ENABLED", default = false)]
    pub tick_enabled: bool,
    #[env("MOOX_JOBS_TICK_TOKEN", default = "")]
    pub tick_token: String,
}

impl Settings {
    pub fn validate(&self) -> laravel::Result<()> {
        if self.concurrency == 0 {
            return Err(laravel::Error::msg(
                "MOOX_JOBS_CONCURRENCY must be at least 1",
            ));
        }
        if self.keep_hours == 0 {
            return Err(laravel::Error::msg(
                "MOOX_JOBS_KEEP_HOURS must be at least 1",
            ));
        }
        if self.tick_enabled && self.tick_token.is_empty() {
            return Err(laravel::Error::msg(
                "MOOX_JOBS_TICK_TOKEN is required when MOOX_JOBS_TICK_ENABLED is true",
            ));
        }
        Ok(())
    }

    pub fn queues(&self) -> Vec<String> {
        let queues: Vec<String> = self
            .queues
            .iter()
            .map(|queue| queue.trim().to_owned())
            .filter(|queue| !queue.is_empty())
            .collect();
        if queues.is_empty() {
            vec![default_queue()]
        } else {
            queues
        }
    }
}

pub fn default_queue() -> String {
    let manager = laravel::queue::manager();
    let connection = manager.default_connection();
    laravel::config()
        .queue
        .connections
        .get(connection)
        .map(|config| config.queue().to_owned())
        .unwrap_or_else(|| "default".to_owned())
}

pub fn settings() -> Settings {
    laravel::config().section::<Settings>().clone()
}
