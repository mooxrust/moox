use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub struct ScheduleProvider;

impl ServiceProvider for ScheduleProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
