use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use laravel::foundation::ApplicationBuilder;
use laravel::testing::MakesConsoleRequests;
use laravel::testing::prelude::*;
use moox_core::{CoreProvider, InstallStep, InstallerRegistry};

struct Recorded(&'static str, Arc<Mutex<Vec<&'static str>>>);

impl InstallStep for Recorded {
    fn name(&self) -> &'static str {
        self.0
    }

    fn priority(&self) -> i32 {
        if self.0 == "later" { 20 } else { 10 }
    }

    fn install(&self) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + '_>> {
        let name = self.0;
        let log = Arc::clone(&self.1);
        Box::pin(async move {
            log.lock().expect("log").push(name);
            Ok(())
        })
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(CoreProvider);
        })
}

fn create() -> laravel::Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn install_runs_registered_steps_in_priority_order(app: laravel::Application) {
    let log = Arc::new(Mutex::new(Vec::new()));
    app.scope({
        let log = Arc::clone(&log);
        async move || {
            let registry = laravel::resolve::<InstallerRegistry>()
                .await
                .expect("registry");
            registry.add(Arc::new(Recorded("later", Arc::clone(&log))));
            registry.add(Arc::new(Recorded("early", log)));
        }
    })
    .await;

    app.command("moox:install")
        .await
        .assert_successful()
        .assert_error_output_contains("Installed early.")
        .assert_error_output_contains("Installed later.");

    assert_eq!(*log.lock().expect("log"), ["early", "later"]);
}

#[laravel::test(app = create)]
async fn install_only_runs_the_named_step(app: laravel::Application) {
    let log = Arc::new(Mutex::new(Vec::new()));
    app.scope({
        let log = Arc::clone(&log);
        async move || {
            let registry = laravel::resolve::<InstallerRegistry>()
                .await
                .expect("registry");
            registry.add(Arc::new(Recorded("early", Arc::clone(&log))));
            registry.add(Arc::new(Recorded("later", log)));
        }
    })
    .await;

    app.command("moox:install --only=later")
        .await
        .assert_successful()
        .assert_error_output_contains("Installed later.");

    assert_eq!(*log.lock().expect("log"), ["later"]);
}
