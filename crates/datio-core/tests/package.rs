use datio_core::DatioCoreProvider;
use datio_source_crates_io::CratesIoProvider;
use datio_source_go::GoProvider;
use datio_source_npm::NpmProvider;
use datio_source_packagist::PackagistProvider;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
            ("PACKAGIST_ENABLED", "false"),
            ("CRATES_IO_ENABLED", "false"),
            ("GO_ENABLED", "false"),
            ("NPM_ENABLED", "false"),
        ])
        .with_providers(|providers| {
            providers.add(PackagistProvider);
            providers.add(CratesIoProvider);
            providers.add(GoProvider);
            providers.add(NpmProvider);
            providers.add(DatioCoreProvider);
        })
        .with_config(|config, _| {
            let db = &mut config.database;
            if let Some(connection) = db.connections.get_mut(&db.default) {
                *connection = connection.clone().initialize(
                    "SET search_path TO public,packagist,crates_io,go_registry,npm_registry",
                );
            }
        })
        .refresh_database()
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_dashboard_api_lists_sources(app: Application) {
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.key", "packagist");
}

#[laravel::test(app = create)]
async fn the_frontend_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Datio Worker")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn a_missing_source_returns_not_found(app: Application) {
    app.get("/api/sources/missing").await.assert_not_found();
}
