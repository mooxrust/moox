use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use laravel::config::queue::FailedJobs;
use laravel::db::{self, col};
use laravel::process;
use laravel::queue::JobId;
use serde::Serialize;

const ALL_PAUSED: &str = "laravel:queues-paused";
const KEPT_FOR: Duration = Duration::from_secs(10 * 365 * 24 * 60 * 60);
const RETRY_BATCH: usize = 50;
static EDITING_FAILURES: AtomicBool = AtomicBool::new(false);

struct FailureAction;

impl FailureAction {
    fn begin() -> laravel::Result<Self> {
        if EDITING_FAILURES.swap(true, Ordering::Acquire) {
            laravel::abort!(409);
        }
        Ok(Self)
    }
}

impl Drop for FailureAction {
    fn drop(&mut self) {
        crate::failures::invalidate();
        EDITING_FAILURES.store(false, Ordering::Release);
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct RetryResult {
    pub requested: u64,
    pub retried: u64,
    pub failed: u64,
}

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

pub async fn retry(query: db::Builder, ids: &[i64]) -> laravel::Result<RetryResult> {
    let _action = FailureAction::begin()?;
    let requested = u64::try_from(ids.len())?;
    let mut retried = 0;
    for batch in ids.chunks(RETRY_BATCH) {
        retried += retry_batch(query.clone(), batch).await.unwrap_or(0);
    }
    Ok(RetryResult {
        requested,
        retried,
        failed: requested - retried,
    })
}

async fn retry_batch(query: db::Builder, ids: &[i64]) -> laravel::Result<u64> {
    let rows: Vec<(i64, String)> = query
        .clone()
        .filter(col("id").is_in(ids))
        .select(["id", "job_id"])
        .order_by("id")
        .get()
        .await?;
    let (rows, jobs): (Vec<_>, Vec<_>) = rows
        .into_iter()
        .filter(|(_, id)| id.parse::<JobId>().is_ok_and(|job| job.to_string() == *id))
        .unzip();
    if rows.is_empty() {
        return Ok(0);
    }
    let mut args = vec!["queue:retry"];
    args.extend(jobs.iter().map(String::as_str));
    let attempted = u64::try_from(rows.len())?;
    if run_raw(&args).await?.successful() {
        return Ok(attempted);
    }
    let remaining = query.filter(col("id").is_in(&rows)).count().await?;
    Ok(attempted.saturating_sub(remaining))
}

pub async fn forget(id: &str) -> laravel::Result<bool> {
    let _action = FailureAction::begin()?;
    let Some(query) = failed_query().await? else {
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

pub async fn failed_query() -> laravel::Result<Option<db::Builder>> {
    let config = laravel::config();
    let FailedJobs::Database(table) = &config.queue.failed else {
        return Ok(None);
    };
    let connection = match &table.connection {
        Some(name) => db::connection(name)?,
        None => db::default_connection()?,
    };
    if !connection.schema().has_table(&table.table).await? {
        return Ok(None);
    }
    Ok(Some(
        connection
            .table(table.table.as_str())
            .use_write_connection(),
    ))
}
