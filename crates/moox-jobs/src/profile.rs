use crate::config::{self, Profile};
use crate::store;

pub async fn current() -> laravel::Result<Profile> {
    let connection = laravel::queue::manager().default_connection().to_owned();
    if let Some((verbosity, density)) = store::load_profile(&connection).await?
        && let Ok(profile) = config::profile(verbosity, density)
    {
        return Ok(profile);
    }
    config::settings().profile()
}

pub async fn save(verbosity: u8, density: u8) -> laravel::Result<Profile> {
    let profile = config::profile(verbosity, density)?;
    let connection = laravel::queue::manager().default_connection().to_owned();
    store::save_profile(&connection, profile.verbosity, profile.density.into()).await?;
    Ok(profile)
}
