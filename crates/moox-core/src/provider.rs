use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::InstallerRegistry;

pub struct CoreProvider;

impl ServiceProvider for CoreProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.singleton(async |_| Ok(InstallerRegistry::new()));
    }
}
