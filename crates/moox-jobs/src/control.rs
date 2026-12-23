use std::time::Duration;

use laravel::db::col;
use laravel::process;

const ALL_PAUSED: &str = "laravel:queues-paused";
const KEPT_FOR: Duration = Duration::from_secs(10 * 365 * 24 * 60 * 60);

pub fn paused_key(connection: &str, queue: &str) -> String {
    format!("laravel:queue-paused:{connection}:{queue}")
}

pub async fn pause(connection: &str, queue: &str) -> laravel::Result<()> {
    laravel::cache::put(&paused_key(connection, queue), true, KEPT_FOR).await
}

pub async fn pause_all() -> laravel::Result<()> {
    laravel::cache::put(ALL_PAUSED, true, KEPT_FOR).await
}

pub async fn resume(connection: &str, queue: &str) -> laravel::Result<()> {
    laravel::cache::forget(&paused_key(connection, queue))
        .await
        .map(drop)
}

pub async fn resume_all() -> laravel::Result<()> {
    laravel::cache::forget(ALL_PAUSED).await.map(drop)
}

pub async fn paused(connection: &str, queue: &str) -> laravel::Result<bool> {
    Ok(all_paused().await? || laravel::cache::has(&paused_key(connection, queue)).await?)
}

pub async fn all_paused() -> laravel::Result<bool> {
    laravel::cache::has(ALL_PAUSED).await
}

pub async fn restart() -> laravel::Result<()> {
    run_command(&["queue:restart"]).await.map(drop)
}

pub async fn retry(ids: &[&str]) -> laravel::Result<()> {
    let mut args = vec!["queue:retry"];
    args.extend(ids.iter().copied());
    run_command(&args).await.map(drop)
}

pub async fn forget(id: &str) -> laravel::Result<bool> {
    let Some(query) = failed_query() else {
        return Ok(false);
    };
    Ok(query.filter(col("job_id").eq(id)).delete().await? > 0)
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

pub async fn tick(timeout: u64) -> laravel::Result<String> {
    let timeout = timeout.clamp(1, 300);
    let result = run_raw(&[
        "queue:work",
        "--max-jobs=1",
        "--stop-when-empty",
        &format!("--max-time={timeout}"),
    ])
    .await?;
    if result.successful() {
        Ok(result.output().into_owned())
    } else {
        Err(laravel::Error::msg(format!(
            "queue tick failed: {}",
            result.error_output()
        )))
    }
}

async fn run_command(args: &[&str]) -> laravel::Result<process::ProcessResult> {
    Ok(run_raw(args).await?.ensure_successful()?)
}

async fn run_raw(args: &[&str]) -> laravel::Result<process::ProcessResult> {
    let program = std::env::current_exe()?;
    let mut command = vec![program.to_string_lossy().into_owned()];
    command.extend(args.iter().map(|arg| (*arg).to_owned()));
    process::run(command).await
}

fn failed_query() -> Option<laravel::db::Builder> {
    match &laravel::config().queue.failed {
        laravel::config::queue::FailedJobs::Database(table) => {
            let query = laravel::db::table(table.table.clone());
            Some(match &table.connection {
                Some(connection) => query.connection(connection.clone()),
                None => query,
            })
        }
        _ => None,
    }
}
