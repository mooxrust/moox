use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_test_crate::MooxTestServiceProvider;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(MooxTestServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_status_api_reports_ok(app: Application) {
    app.get("/api/status")
        .await
        .assert_ok()
        .assert_json(json!({ "name": "moox-test", "status": "ok" }));
}

#[laravel::test(app = create)]
async fn the_frontend_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn a_client_route_returns_the_shell(app: Application) {
    app.get("/about")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}
