use laravel::console::{Console, command};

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
        "Starting worker for queues {queues} with concurrency {concurrency}."
    ));
    keep_worker_running(&queues, concurrency).await
}

async fn keep_worker_running(queues: &str, concurrency: u16) -> laravel::Result<u8> {
    let program = std::env::current_exe()?;
    loop {
        let mut child = tokio::process::Command::new(&program)
            .args([
                "queue:work",
                &format!("--queue={queues}"),
                &format!("--concurrency={concurrency}"),
            ])
            .kill_on_drop(true)
            .spawn()?;
        tokio::select! {
            status = child.wait() => {
                let status = status?;
                if !status.success() {
                    return Ok(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1));
                }
            }
            _ = stop_requested() => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                return Ok(0);
            }
        }
    }
}

async fn stop_requested() -> laravel::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate())?;
        let mut interrupt = signal(SignalKind::interrupt())?;
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await?;
        Ok(())
    }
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
