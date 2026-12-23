use laravel::console::{Console, command};
use laravel::process;

use crate::config;
use crate::store;
use crate::supervise;

#[command("moox-jobs:work", long_running)]
pub async fn work(
    #[arg(long)] concurrency: Option<u16>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let settings = config::settings();
    let concurrency = concurrency.unwrap_or(settings.concurrency);
    let queues = settings.queues().join(",");
    console.info(format!(
        "Starting one platform worker for queues {queues} with concurrency {concurrency}."
    ));
    let program = std::env::current_exe()?;
    let result = process::run([
        program.to_string_lossy().into_owned(),
        "queue:work".to_owned(),
        format!("--queue={queues}"),
        format!("--concurrency={concurrency}"),
    ])
    .await?;
    Ok(u8::try_from(result.exit_code().unwrap_or(1)).unwrap_or(1))
}

#[command("moox-jobs:prune")]
pub async fn prune(console: &mut Console) -> laravel::Result<()> {
    let (runs, workers) = store::prune().await?;
    console.success(format!(
        "Pruned {runs} recorded runs and {workers} old workers."
    ));
    Ok(())
}

#[command("moox-jobs:supervise")]
pub async fn supervise_worker(
    #[arg(long)] load: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let path = supervise::install(load).await?;
    console.success(format!("Wrote worker unit {path}."));
    Ok(())
}
