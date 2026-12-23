use crate::{Settings, client::package, jobs::*};
use laravel::{
    Error, Result,
    console::command,
    queue::{self, Job},
};

pub fn due(interval: i64, offset: i64) -> bool {
    let minute = laravel::now().timestamp().as_second() / 60;
    minute % 60 != 0
        && ((minute - offset) % interval == 0
            || (minute % 60 == 1 && (minute - offset - 1) % interval == 0))
}
async fn enqueue(job: impl Job) -> Result<()> {
    if !enabled() || !laravel::config().section::<Settings>().contact() {
        return Err(Error::msg(
            "Enable Packagist and configure PACKAGIST_USER_AGENT with a real contact email",
        ));
    }
    queue::dispatch(job).await?;
    Ok(())
}
#[command("packagist:discover")]
pub async fn discover() -> Result<()> {
    enqueue(DiscoverPackages {
        full: false,
        revalidate: false,
        after: None,
    })
    .await
}
#[command("packagist:import-all")]
pub async fn import_all() -> Result<()> {
    enqueue(DiscoverPackages {
        full: false,
        revalidate: false,
        after: None,
    })
    .await
}
#[command("packagist:import")]
pub async fn import(name: String) -> Result<()> {
    package(&name)?;
    enqueue(FetchPackage { name }).await
}
#[command("packagist:metadata")]
pub async fn metadata(name: String, #[arg(long)] dev: bool) -> Result<()> {
    package(&name)?;
    if dev {
        enqueue(FetchPackageDevelopmentMetadata {
            name,
            minimum: None,
        })
        .await
    } else {
        enqueue(FetchPackageMetadata {
            name,
            minimum: None,
        })
        .await
    }
}
#[command("packagist:sync")]
pub async fn sync() -> Result<()> {
    enqueue(SyncChanges).await
}
#[command("packagist:statistics")]
pub async fn statistics() -> Result<()> {
    enqueue(FetchGlobalStatistics).await
}
#[command("packagist:advisories")]
pub async fn advisories(names: Vec<String>) -> Result<()> {
    enqueue(FetchSecurityAdvisories { names }).await
}
#[command("packagist:dependents")]
pub async fn dependents() -> Result<()> {
    enqueue(DeriveDependents).await
}
#[command("packagist:popular")]
pub async fn popular() -> Result<()> {
    enqueue(FetchPopularPackages { page: 1 }).await
}
