use datio_source_crates_io::{
    CratesIoProvider,
    archives::RefreshDownloadArchive,
    jobs::{DiscoverChanges, RefreshCrates, RefreshRegistry, RefreshVersions},
};
use laravel::{db, http::client, queue, testing::prelude::*};
use serde_json::json;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(CratesIoProvider);
        })
        .with_envs([
            ("CRATES_IO_ENABLED", "true"),
            (
                "CRATES_IO_USER_AGENT",
                "Datio test (mailto:fixtures@datio.local)",
            ),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .with_config(|config, _| {
            let db = &mut config.database;
            if let Some(connection) = db.connections.get_mut(&db.default) {
                *connection = connection
                    .clone()
                    .initialize("SET search_path TO public,crates_io");
            }
        })
        .refresh_database()
        .create()
}

#[laravel::test(app=create)]
async fn local_worker_dispatches_only_after_the_dump_and_respects_intervals(
    app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();
    app.tick("crates-io:dispatch").await?;
    queue.assert_not_pushed::<DiscoverChanges>();

    snapshot().await?;
    app.tick("crates-io:dispatch").await?;
    app.tick("crates-io:dispatch").await?;

    queue.assert_pushed_times::<DiscoverChanges>(1);
    queue.assert_pushed_times::<RefreshCrates>(1);
    queue.assert_pushed_times::<RefreshVersions>(1);
    queue.assert_pushed_times::<RefreshRegistry>(1);
    queue.assert_pushed_times::<RefreshDownloadArchive>(1);
    Ok(())
}

#[laravel::test(app=create)]
async fn api_updates_preserve_dump_ids_and_track_new_versions(
    app: Application,
) -> laravel::Result<()> {
    snapshot().await?;
    db::query!(
        "INSERT INTO crates_io.crates (id,name,updated_at,created_at,readme,trustpub_only)
         VALUES (42,'sample','2026-01-01','2025-01-01','dump readme',false)"
    )
    .statement()
    .await?;
    let _http = client::fake()
        .prevent_stray_requests()
        .with("*/crates?sort=recent-updates&per_page=100", json!({
            "crates":[{"name":"sample","updated_at":"2026-01-02T00:00:00Z"}], "meta":{"next_page":null}
        }))
        .with("*/sample/owners", json!({"users":[{"kind":"team","id":13,"name":"Core","login":"github:example:core"}]}))
        .with("*/sample/1.2.3/dependencies", json!({"dependencies":[
            {"id":601,"version_id":70,"crate_id":"other-crate","req":"^1","optional":false,"default_features":true,"features":[],"kind":"normal"}
        ]}))
        .with("*/sample/1.2.3/downloads", json!({"version_downloads":[{"version":70,"date":"2026-01-02","downloads":12}]}))
        .with("*/sample/downloads", json!({"version_downloads":[{"version":70,"date":"2026-01-02","downloads":10}]}))
        .with("*/crates/sample", json!({
            "crate":{"name":"sample","created_at":"2025-01-01T00:00:00Z","updated_at":"2026-01-02T00:00:00Z",
                     "downloads":42,"trustpub_only":false,"default_version":"1.2.3","num_versions":1},
            "categories":[{"slug":"tools","category":"Tools","description":"Tools","crates_cnt":1,"created_at":"2025-01-01T00:00:00Z"}],
            "keywords":[{"keyword":"tooling","crates_cnt":1,"created_at":"2025-01-01T00:00:00Z"}],
            "versions":[{"id":70,"num":"1.2.3","created_at":"2026-01-02T00:00:00Z","updated_at":"2026-01-02T00:00:00Z",
                         "yanked":false,"features":{},"downloads":10,"crate_size":42,"checksum":"aa","published_by":null}]
        }));

    app.job(DiscoverChanges).await.assert_succeeded();
    app.job(RefreshCrates).await.assert_succeeded();
    app.job(RefreshVersions).await.assert_succeeded();

    app.assert_database_has("crates_io.crates", json!({"id":42,"readme":"dump readme"}))
        .await;
    app.assert_database_has(
        "crates_io.crate_owners",
        json!({"crate_id":42,"owner_id":13,"owner_kind":1}),
    )
    .await;
    app.assert_database_has(
        "crates_io.default_versions",
        json!({"crate_id":42,"version_id":70}),
    )
    .await;
    app.assert_database_has(
        "crates_io.dependencies",
        json!({"id":601,"target_name":"other_crate"}),
    )
    .await;
    app.assert_database_has(
        "crates_io.version_downloads",
        json!({"version_id":70,"downloads":12}),
    )
    .await;
    app.assert_database_has(
        "crates_io.versions",
        json!({"id":70,"pending_details":false}),
    )
    .await;
    Ok(())
}

#[laravel::test(app=create)]
async fn download_archive_walks_backwards_and_skips_missing_days(
    app: Application,
) -> laravel::Result<()> {
    snapshot().await?;
    db::query!(
        "INSERT INTO crates_io.crates (id,name,updated_at,created_at,readme,trustpub_only)
         VALUES (42,'sample','2026-01-01','2025-01-01','dump readme',false)"
    )
    .statement()
    .await?;
    db::query!(
        "INSERT INTO crates_io.versions (id, crate_id, num, num_no_build, updated_at, created_at, downloads, features, yanked, crate_size, categories, keywords, tar_sha256)
         VALUES (70, 42, '1.2.3', '1.2.3', '2026-01-01', '2026-01-01', 10, '{{}}', false, 42, ARRAY[]::text[], ARRAY[]::text[], decode('aa','hex'))"
    )
    .statement()
    .await?;
    let _http = client::fake()
        .prevent_stray_requests()
        .with("*/2025-10-02.csv", "version_id,downloads\n70,12\n")
        .with("*/2025-10-01.csv", 404)
        .with("*/2025-09-30.csv", 404)
        .with("*/2025-09-29.csv", 404)
        .with("*/2025-09-28.csv", 404)
        .with("*/2025-09-27.csv", 404)
        .with("*/2025-09-26.csv", 404);
    app.job(RefreshDownloadArchive).await.assert_succeeded();
    app.assert_database_has(
        "crates_io.version_downloads",
        json!({"version_id":70,"downloads":12}),
    )
    .await;
    assert_eq!(
        db::query!(
            "SELECT (through_at AT TIME ZONE 'UTC')::date::text FROM crates_io.sync_state WHERE name='download-archive'"
        )
        .scalar::<String>()
        .await?
        .as_deref(),
        Some("2025-09-26")
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn changes_resume_after_a_page_fails(app: Application) -> laravel::Result<()> {
    snapshot().await?;
    let first = client::fake()
        .prevent_stray_requests()
        .with(
            "*/crates?sort=recent-updates&per_page=100",
            json!({"crates":[{"name":"newer","updated_at":"2026-01-03T00:00:00Z"}],"meta":{"next_page":"?seek=second"}}),
        )
        .with("*/crates?seek=second", 500);
    app.job(DiscoverChanges).await.assert_failed();
    app.assert_database_has("crates_io.pending_crates", json!({"name":"newer"}))
        .await;
    app.assert_database_has(
        "crates_io.sync_state",
        json!({"name":"changes","next_page":"?seek=second","finished_at":null}),
    )
    .await;
    drop(first);

    let _next = client::fake().prevent_stray_requests().with(
        "*/crates?seek=second",
        json!({"crates":[{"name":"older","updated_at":"2026-01-02T00:00:00Z"}],"meta":{"next_page":null}}),
    );
    app.job(DiscoverChanges).await.assert_succeeded();
    app.assert_database_has("crates_io.pending_crates", json!({"name":"older"}))
        .await;
    assert_eq!(
        db::query!("SELECT (through_at AT TIME ZONE 'UTC')::date::text FROM crates_io.sync_state WHERE name='changes'")
            .scalar::<String>()
            .await?
            .as_deref(),
        Some("2026-01-03")
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn registry_refresh_updates_totals_and_adds_categories(
    app: Application,
) -> laravel::Result<()> {
    snapshot().await?;
    let _http = client::fake()
        .prevent_stray_requests()
        .with("*/summary", json!({"num_downloads":101}))
        .with("*/categories?per_page=100&page=1", json!({
            "categories":[{"slug":"tools","category":"Tools","description":"Tools","crates_cnt":3,"created_at":"2025-01-01T00:00:00Z"}],
            "meta":{"total":1}
        }));
    app.job(RefreshRegistry).await.assert_succeeded();
    app.assert_database_has("crates_io.metadata", json!({"total_downloads":101}))
        .await;
    app.assert_database_has(
        "crates_io.categories",
        json!({"slug":"tools","crates_cnt":3}),
    )
    .await;
    Ok(())
}

async fn snapshot() -> laravel::Result<()> {
    let metadata = json!({"timestamp":"2026-01-01T00:00:00Z"});
    db::query!("INSERT INTO crates_io.dump_import (snapshot_at, imported_at, metadata) VALUES ('2026-01-01', now(), {metadata})")
        .statement().await?;
    Ok(())
}
