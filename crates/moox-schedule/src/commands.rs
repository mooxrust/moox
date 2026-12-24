use laravel::console::{Console, command};

use crate::supervise;

#[command("moox-schedule:supervise")]
pub async fn supervise_scheduler(
    #[arg(long)] load: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let path = supervise::install(load).await?;
    console.success(format!("Wrote scheduler unit {path}."));
    Ok(())
}
