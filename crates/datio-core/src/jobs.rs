use laravel::{
    Error, Result,
    console::command,
    queue::{Queueable, job},
    time::ToSpan,
};

use crate::{Settings, sources, statistics, store};

#[derive(Queueable)]
pub struct CollectSource {
    pub key: String,
    pub platform_id: String,
}

#[job(queue = "datio-status", unique_for = 10.minutes(), tries = 2, backoff = 1.minutes(), timeout = 5.minutes())]
impl CollectSource {
    fn unique_id(&self) -> String {
        format!("{}:{}", self.platform_id, self.key)
    }

    pub async fn handle(self) -> Result<()> {
        if self.platform_id != laravel::config().section::<Settings>().platform_id {
            return Err(Error::msg("Source observation belongs to another platform"));
        }
        refresh_source(&self.key).await
    }
}

pub async fn refresh_source(key: &str) -> Result<()> {
    let config = laravel::config();
    if !config.section::<Settings>().is_worker() {
        return Err(Error::msg("Only a Datio worker can collect source status"));
    }
    let driver = sources::drivers()
        .into_iter()
        .find(|driver| driver.definition.key == key)
        .ok_or_else(|| Error::msg("Source implementation is not installed"))?;
    store::register(&driver).await?;
    let attempted_at = laravel::now().timestamp();
    store::begin(&driver.definition.id, attempted_at).await?;
    let id = &driver.definition.id;
    if !(driver.enabled)() {
        return store::disabled(id, attempted_at).await;
    }
    let revision = laravel::db::query!("SELECT revision FROM datio.sources WHERE id={id}::uuid")
        .scalar::<i32>()
        .await?;
    if revision != Some(driver.definition.revision as i32) {
        store::failed(id, attempted_at).await?;
        return Err(Error::msg(
            "Installed source implementation does not match the stored definition revision",
        ));
    }
    let collect = async {
        if config.app.env == laravel::config::app::Environment::Testing {
            (driver.collect)().await
        } else {
            laravel::db::using_connection("datio-collector", (driver.collect)()).await
        }
    };
    let result = laravel::task::timeout(240.seconds(), collect)
        .await
        .map_err(|error| Error::msg(error.to_string()))
        .and_then(|result| result);
    match result {
        Ok(observation) => {
            if let Err(error) = store::save(&driver.definition.id, attempted_at, observation).await
            {
                store::failed(&driver.definition.id, attempted_at).await?;
                return Err(error);
            }
            Ok(())
        }
        Err(error) => {
            store::failed(&driver.definition.id, attempted_at).await?;
            Err(error)
        }
    }
}

/// Calculates the statistics of all sources of this platform.
#[derive(Queueable)]
pub struct CalculateStatistics {
    pub platform_id: String,
}

#[job(queue = "datio-status", unique_for = 30.minutes(), tries = 2, backoff = 5.minutes(), timeout = 5.minutes())]
impl CalculateStatistics {
    fn unique_id(&self) -> String {
        self.platform_id.clone()
    }

    pub async fn handle(self) -> Result<()> {
        if self.platform_id != laravel::config().section::<Settings>().platform_id {
            return Err(Error::msg("Statistics belong to another platform"));
        }
        refresh_statistics().await
    }
}

#[command("datio:statistics:refresh")]
pub async fn refresh_statistics() -> Result<()> {
    let config = laravel::config();
    if !config.section::<Settings>().is_worker() {
        return Err(Error::msg(
            "Only a Datio worker can calculate source statistics",
        ));
    }
    if config.app.env == laravel::config::app::Environment::Testing {
        return statistics::refresh().await;
    }
    laravel::db::using_connection("datio-collector", statistics::refresh()).await
}

#[command("datio:statistics:dispatch")]
pub async fn dispatch_statistics() -> Result<()> {
    let platform_id = {
        let config = laravel::config();
        let settings = config.section::<Settings>();
        if !settings.is_worker() {
            return Ok(());
        }
        settings.platform_id.clone()
    };
    CalculateStatistics { platform_id }.dispatch().await?;
    Ok(())
}

#[command("datio:sources:register")]
pub async fn register() -> Result<()> {
    store::register_sources().await
}

#[command("datio:sources:import")]
pub async fn import(
    /// JSON array of versioned SourceDefinition objects; does not install implementations or start jobs.
    path: std::path::PathBuf,
) -> Result<()> {
    let contents = std::fs::read_to_string(path)?;
    let definitions: Vec<sources::SourceDefinition> = serde_json::from_str(&contents)
        .map_err(|error| Error::msg(format!("Invalid source catalog: {error}")))?;
    laravel::db::transaction(async |_| {
        for definition in definitions {
            store::upsert_definition(&definition).await?;
        }
        Ok(())
    })
    .await
}

#[command("datio:status:dispatch")]
pub async fn dispatch() -> Result<()> {
    if !laravel::config().section::<Settings>().is_worker() {
        return Ok(());
    }
    store::register_sources().await?;
    for driver in sources::drivers() {
        CollectSource {
            key: driver.definition.key,
            platform_id: laravel::config().section::<Settings>().platform_id.clone(),
        }
        .dispatch()
        .await?;
    }
    Ok(())
}

#[command("datio:status:refresh")]
pub async fn refresh(
    /// Collect only this installed source; omit to collect all sources.
    source: Option<String>,
) -> Result<()> {
    store::register_sources().await?;
    if let Some(key) = source {
        return refresh_source(&key).await;
    }
    let mut failure = None;
    for driver in sources::drivers() {
        if let Err(error) = refresh_source(&driver.definition.key).await {
            laravel::report(Error::msg(error.to_string()));
            if failure.is_none() {
                failure = Some(error);
            }
        }
    }
    failure.map_or(Ok(()), Err)
}
