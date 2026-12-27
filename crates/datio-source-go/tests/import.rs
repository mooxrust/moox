use datio_source_go::{
    GoProvider, catalog,
    jobs::{DiscoverModules, FetchManifests, FetchModuleDetails},
};
use laravel::{db, http::client, testing::prelude::*};
use serde_json::json;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(datio_source_repositories::RepositoriesProvider);
            providers.add(GoProvider);
        })
        .with_envs([
            ("GO_ENABLED", "true"),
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
                    .initialize("SET search_path TO public,go_registry");
            }
        })
        .refresh_database()
        .create()
}

#[laravel::test(app=create)]
async fn go_import_replays_timestamp_boundaries_and_exposes_manifest_dependencies(
    app: Application,
) -> laravel::Result<()> {
    let first = r#"{"Path":"github.com/Example/Lib","Version":"v1.0.0","Timestamp":"2026-01-02T03:04:05.123456789Z"}"#;
    let second = format!(
        "{first}\n{}",
        r#"{"Path":"golang.org/x/sample","Version":"v0.1.0","Timestamp":"2026-01-02T03:04:05.123456789Z"}"#
    );
    let _http = client::fake()
        .prevent_stray_requests()
        .with("*/index?limit=2000&since=2026-01-02T03%3A04%3A05.123456789Z", second)
        .with("*/index?limit=2000", first)
        .with(
            "*/cached-only/github.com/!example/!lib/@v/v1.0.0.mod",
            "module github.com/Example/Lib\n\ngo 1.24.0\n\nrequire (\n golang.org/x/net v0.2.0\n golang.org/x/text v0.1.0 // indirect\n)\n",
        )
        .with("*/cached-only/golang.org/x/sample/@v/v0.1.0.mod", 410)
        .with(
            "*/cached-only/github.com/!example/!lib/@v/v1.0.0.info",
            json!({"Version":"v1.0.0","Time":"2026-01-02T03:04:05Z"}),
        )
        .with("*/cached-only/golang.org/x/sample/@v/v0.1.0.info", 410);

    app.job(DiscoverModules).await.assert_succeeded();
    app.job(DiscoverModules).await.assert_succeeded();
    app.job(FetchModuleDetails).await.assert_succeeded();
    app.job(FetchManifests).await.assert_succeeded();

    let summary = catalog().await?;
    assert_eq!(
        (
            summary.modules,
            summary.versions,
            summary.parsed_manifests,
            summary.unavailable_manifests
        ),
        (2, 2, 1, 1)
    );
    // The index lists the version, so a proxy that serves no manifest for it
    // is recorded on the version instead of removing it from the catalog.
    assert_eq!(
        db::query!(
            "SELECT manifest_status FROM go_registry.versions v
             JOIN go_registry.modules m ON m.id=v.module_id
             WHERE m.path='golang.org/x/sample'"
        )
        .scalar::<String>()
        .await?
        .as_deref(),
        Some("unavailable")
    );
    assert_eq!(
        db::query!("SELECT cursor FROM go_registry.sync_state")
            .scalar::<String>()
            .await?
            .as_deref(),
        Some("2026-01-02T03:04:05.123456789Z")
    );
    assert_eq!(
        db::query!(
            "SELECT dependencies FROM go_registry.versions v
             JOIN go_registry.modules m ON m.id=v.module_id
             WHERE m.path='github.com/Example/Lib'"
        )
        .scalar::<serde_json::Value>()
        .await?,
        Some(json!([
            {"path":"golang.org/x/net","version":"v0.2.0","indirect":false},
            {"path":"golang.org/x/text","version":"v0.1.0","indirect":true}
        ]))
    );
    app.assert_database_has(
        "repositories.orders",
        json!({
            "host": "github.com",
            "path": "example/lib",
            "reported_from": "go"
        }),
    )
    .await;
    Ok(())
}
