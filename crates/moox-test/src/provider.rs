use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::status;

pub struct MooxTestServiceProvider;

impl ServiceProvider for MooxTestServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.views()
            .namespace("moox-test", laravel::embed!("resources/views"));
        app.routing()
            .assets("moox-webshell", laravel::embed!("shell/dist"));
        app.routing().web(|route| {
            route.get("/", status::show);
            route.fallback(status::show);
        });
        app.routing().api(|route| {
            route.get("/status", status::status);
        });
    }
}
