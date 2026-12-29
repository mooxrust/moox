use datio_source_go::{
    GoProvider, catalog,
    jobs::{DiscoverModules, FetchManifests, FetchModuleDetails, FetchVulnerabilities},
    mode,
};
use datio_sync::Mode;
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
            ("GO_CONCURRENCY", "1"),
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

#[laravel::test(app=create)]
async fn received_go_data_is_stored_whole_without_nul_bytes(
    app: Application,
) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "*/index?limit=2000",
            r#"{"Path":"example.com/a","Version":"v1.0.0","Timestamp":"2026-01-02T03:04:05Z","Unknown":{"kept":true}}
{"Path":"example.com/b","Version":"v1.0.0","Timestamp":"2026-01-02T03:04:06Z"}"#,
        )
        .with(
            "*/example.com/a/@v/v1.0.0.mod",
            "module example.com/a\n\ngo 1.24.0 // a\u{0}b\n",
        )
        .with("*/example.com/b/@v/v1.0.0.mod", 410)
        .with(
            "*/example.com/a/@v/v1.0.0.info",
            json!({"Version":"v1.0.0","Unknown":"a\u{0}b"}),
        )
        .with("*/example.com/b/@v/v1.0.0.info", 410);
    app.job(DiscoverModules).await.assert_succeeded();
    app.job(FetchManifests).await.assert_succeeded();
    let stored = db::query!(
        "SELECT jsonb_agg(jsonb_build_array(index_extra, go_mod, manifest_status, info) ORDER BY id)
         FROM go_registry.versions"
    )
    .scalar::<serde_json::Value>()
    .await?;
    assert_eq!(
        stored,
        Some(json!([
            [{"Unknown":{"kept":true}}, "module example.com/a\n\ngo 1.24.0 // ab\n", "parsed",
             {"Version":"v1.0.0","Unknown":"ab"}],
            [null, null, "unavailable", null]
        ]))
    );
    let extra_is_null =
        db::query!("SELECT count(*) FROM go_registry.versions WHERE index_extra IS NULL")
            .scalar::<i64>()
            .await?;
    assert_eq!(extra_is_null, Some(1));
    Ok(())
}

#[laravel::test(app=create)]
async fn the_vulnerability_index_is_stored_and_keeps_removed_modules(
    app: Application,
) -> laravel::Result<()> {
    let first =
        json!({"path":"example.com/a","vulns":[{"id":"GO-2026-0001","fixed":"1.2.0"}],"unknown":1});
    let second = json!({"path":"example.com/b","vulns":[{"id":"GO-2026-0002"}]});
    let updated = json!({"path":"example.com/b","vulns":[]});
    let _http = client::fake().prevent_stray_requests().with(
        "https://vuln.go.dev/index/modules.json",
        client::sequence()
            .push(json!([first, second]))
            .push(json!([updated]))
            .push(json!([])),
    );
    app.job(FetchVulnerabilities).await.assert_succeeded();
    app.job(FetchVulnerabilities).await.assert_succeeded();
    app.job(FetchVulnerabilities).await.assert_failed();
    let stored = db::query!(
        "SELECT jsonb_agg(jsonb_build_array(data, removed_at IS NOT NULL) ORDER BY path)
         FROM go_registry.vulnerabilities"
    )
    .scalar::<serde_json::Value>()
    .await?;
    assert_eq!(stored, Some(json!([[first, true], [updated, false]])));
    Ok(())
}

#[laravel::test(app=create)]
async fn tagged_versions_are_fetched_before_newer_pseudo_versions(
    app: Application,
) -> laravel::Result<()> {
    db::query!(
        "WITH module AS (
             INSERT INTO go_registry.modules (path) VALUES ('example.com/a') RETURNING id
         )
         INSERT INTO go_registry.versions (module_id, version, indexed_at)
         SELECT id, version, indexed_at::timestamptz FROM module, (VALUES
             ('v1.0.0', '2026-01-01'),
             ('v1.1.0', '2026-01-02'),
             ('v1.1.1-0.20260103000000-abcdef012345', '2026-01-03'),
             ('v0.0.0-20260104000000-abcdef012345', '2026-01-04')
         ) AS added (version, indexed_at)"
    )
    .statement()
    .await?;
    let http = client::fake().prevent_stray_requests().with("*", 410);
    app.job(FetchManifests).await.assert_succeeded();
    drop(http);

    // One request at a time, so versions are checked in the order they were chosen.
    let checked = db::query!(
        "SELECT jsonb_agg(version ORDER BY checked_at) FROM go_registry.versions
         WHERE manifest_status = 'unavailable'"
    )
    .scalar::<serde_json::Value>()
    .await?;
    assert_eq!(
        checked,
        Some(json!([
            "v1.1.0",
            "v1.0.0",
            "v0.0.0-20260104000000-abcdef012345",
            "v1.1.1-0.20260103000000-abcdef012345"
        ]))
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn a_new_module_does_not_reopen_the_initialization(app: Application) -> laravel::Result<()> {
    db::query!("UPDATE go_registry.sync_state SET cursor='2026-01-01T00:00:00Z', caught_up=true, last_index_poll_at=now()")
        .statement()
        .await?;
    assert_eq!(mode().await?, Mode::Initializing);
    app.job(FetchModuleDetails).await.assert_succeeded();
    assert!(catalog().await?.finalized_at.is_some());

    db::query!("INSERT INTO go_registry.modules (path) VALUES ('example.com/new')")
        .statement()
        .await?;
    assert_eq!(mode().await?, Mode::Normal);
    Ok(())
}
