use laravel::console::{Console, command};

use crate::InstallerRegistry;

#[command("moox:install")]
pub async fn install(
    #[arg(long = "only")] only: Vec<String>,
    #[arg(long = "skip")] skip: Vec<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let registry = laravel::resolve::<InstallerRegistry>().await?;
    let ran = registry.run(&only, &skip).await?;
    if ran.is_empty() {
        console.info("No installation steps ran.");
        return Ok(());
    }
    for name in ran {
        console.success(format!("Installed {name}."));
    }
    Ok(())
}
