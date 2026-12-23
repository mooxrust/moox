use datio_source_npm::{
    NpmProvider, catalog,
    jobs::{DiscoverPackages, FetchPackages, RefreshDownloads},
};
use laravel::{db, http::client, testing::prelude::*};
use serde_json::json;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(NpmProvider);
        })
        .with_envs([
            ("NPM_ENABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .with_config(|config, _| {
            let db = &mut config.database;
            if let Some(connection) = db.connections.get_mut(&db.default) {
                *connection = connection
                    .clone()
                    .initialize("SET search_path TO public,npm_registry");
            }
        })
        .refresh_database()
        .create()
}

#[laravel::test(app=create)]
async fn npm_import_exposes_scoped_package_data_and_applies_tombstones(
    app: Application,
) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "*/_changes?since=0&limit=1000",
            json!({
                "last_seq":10,
                "results":[{"id":"retired","seq":5,"deleted":true},{"id":"@fixture/sample","seq":10}]
            }),
        )
        .with(
            "*/_changes?since=10&limit=1000",
            json!({
                "last_seq":15,
                "results":[{"id":"@fixture/sample","seq":15,"deleted":true}]
            }),
        )
        .with(
            "registry.npmjs.org/%40fixture%2Fsample",
            json!({
                "name":"@fixture/sample","description":"An npm fixture",
                "dist-tags":{"latest":"1.0.0"},"maintainers":[{"name":"maintainer","email":"unused@example.com"}],
                "versions":{"1.0.0":{"dependencies":{"example":"^2"},"dist":{"integrity":"sha512-fixture"}}},
                "time":{"1.0.0":"2026-01-02T03:04:05.000Z"}
            }),
        )
        .with(
            "*/downloads/point/last-week/%40fixture%2Fsample",
            json!({
                "package":"@fixture/sample","downloads":34,"start":"2026-01-01","end":"2026-01-07"
            }),
        );

    app.job(DiscoverPackages).await.assert_succeeded();
    app.job(FetchPackages).await.assert_succeeded();
    app.job(RefreshDownloads).await.assert_succeeded();
    let summary = catalog().await?;
    assert_eq!(
        (
            summary.packages,
            summary.enriched,
            summary.versions,
            summary.downloads_tracked
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(
        db::query!("SELECT maintainers FROM npm_registry.packages WHERE name='@fixture/sample'")
            .scalar::<serde_json::Value>()
            .await?,
        Some(json!(["maintainer"]))
    );
    assert_eq!(
        db::query!("SELECT downloads FROM npm_registry.packages WHERE name='@fixture/sample'")
            .scalar::<i64>()
            .await?,
        Some(34)
    );
    assert_eq!(
        db::query!("SELECT metadata FROM npm_registry.versions WHERE version='1.0.0'")
            .scalar::<serde_json::Value>()
            .await?
            .and_then(|value| value.get("dependencies").cloned()),
        Some(json!({"example":"^2"}))
    );

    app.job(DiscoverPackages).await.assert_succeeded();
    assert_eq!(
        db::query!("SELECT sequence FROM npm_registry.sync_state")
            .scalar::<i64>()
            .await?,
        Some(15)
    );
    app.assert_database_count("npm_registry.versions", 0).await;
    Ok(())
}

#[laravel::test(app=create)]
async fn unpublished_packages_are_stored_as_deleted(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "*/_changes?since=0&limit=1000",
            json!({
                "last_seq":3,
                "results":[{"id":"gone-package","seq":3}]
            }),
        )
        .with(
            "registry.npmjs.org/gone-package",
            json!({
                "name":"gone-package",
                "time":{"unpublished":{"time":"2026-01-02T03:04:05.000Z"}}
            }),
        );

    app.job(DiscoverPackages).await.assert_succeeded();
    app.job(FetchPackages).await.assert_succeeded();
    assert_eq!(
        db::query!("SELECT deleted FROM npm_registry.packages WHERE name='gone-package'")
            .scalar::<bool>()
            .await?,
        Some(true)
    );
    Ok(())
}
