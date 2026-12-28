use datio_source_crates_io::{
    CratesIoProvider,
    archives::RefreshDownloadArchive,
    jobs::{DiscoverChanges, RefreshCrates, RefreshRegistry, RefreshVersions},
};
use laravel::{db, http::client, queue, testing::prelude::*};
use serde_json::json;

fn test_url() -> String {
    std::env::var("CRATES_IO_TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres@127.0.0.1/datio_worker".into())
}

fn create() -> Application {
    let url = test_url();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(datio_source_repositories::RepositoriesProvider);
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
            ("DATABASE_URL", url.as_str()),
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
async fn dump_cutover_is_atomic_and_keeps_archive_history(
    _app: Application,
) -> laravel::Result<()> {
    let database: String = db::query!("SELECT current_database()")
        .scalar()
        .await?
        .unwrap();
    let mut config = test_url().parse::<tokio_postgres::Config>().unwrap();
    config.dbname(&database);
    let (mut writer, connection) = config.connect(tokio_postgres::NoTls).await.unwrap();
    tokio::spawn(connection);
    let (reader, connection) = config.connect(tokio_postgres::NoTls).await.unwrap();
    tokio::spawn(connection);
    reader
        .batch_execute("SET statement_timeout = '2s'")
        .await
        .unwrap();
    let mut fixture = writer.transaction().await.unwrap();
    fixture.batch_execute(
        "INSERT INTO crates_io.version_downloads VALUES
            (1,1,'2025-11-30'), (1,2,'2025-12-01'), (1,3,'2025-12-15');
         INSERT INTO crates_io.sync_state (name,through_at) VALUES ('download-archive','2025-11-30 UTC');
         INSERT INTO crates_io.dump_import (snapshot_at,imported_at,metadata) VALUES (now(),now(),'{}')"
    ).await.unwrap();
    for (downloads, rollback) in [(7, false), (8, true), (9, false)] {
        let tx = fixture.transaction().await.unwrap();
        tx.batch_execute("SET LOCAL datio.dump_catalog = 'crates,versions,dependencies,metadata'")
            .await
            .unwrap();
        tx.batch_execute(include_str!("../database/stage_dump.sql"))
            .await
            .unwrap();
        tx.execute(
            "INSERT INTO crates_io_stage.version_downloads VALUES
                    (1,$1,'2025-12-15'),(1,4,'2026-01-02')",
            &[&downloads],
        )
        .await
        .unwrap();
        if downloads == 7 {
            reader
                .batch_execute(
                    "SELECT * FROM crates_io.dump_import;
                                  SELECT * FROM crates_io.crates;
                                  SELECT * FROM crates_io.version_downloads",
                )
                .await
                .unwrap();
        }
        tx.batch_execute(include_str!("../database/publish_dump.sql"))
            .await
            .unwrap();
        if rollback {
            tx.rollback().await.unwrap();
        } else {
            tx.batch_execute(
                "INSERT INTO crates_io.dump_import (snapshot_at,imported_at,metadata)
                              VALUES (now(),now(),'{}')",
            )
            .await
            .unwrap();
            tx.commit().await.unwrap();
        }
        let values: Vec<i32> = fixture
            .query_one(
                "SELECT array_agg(downloads ORDER BY date) FROM crates_io.version_downloads",
                &[],
            )
            .await
            .unwrap()
            .get(0);
        assert_eq!(values, [1, 2, if rollback { 7 } else { downloads }, 4]);
        let preserved: bool = fixture
            .query_one(
                "SELECT through_at = '2025-11-30 UTC'::timestamptz FROM crates_io.sync_state
             WHERE name = 'download-archive'",
                &[],
            )
            .await
            .unwrap()
            .get(0);
        assert!(preserved);
    }
    fixture.rollback().await.unwrap();
    Ok(())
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
        .with("https://index.crates.io/sa/mp/sample", json!({
            "vers":"1.2.3", "yanked":false, "deps":[{"name":"other-crate", "req":"^1", "optional":false,
            "default_features":true, "features":[], "kind":"normal"}]
        }).to_string())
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
        json!({"version_id":70,"target_name":"other_crate"}),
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
async fn refresh_crates_continues_past_a_failed_crate(app: Application) -> laravel::Result<()> {
    snapshot().await?;
    db::query!(
        "INSERT INTO crates_io.pending_crates (name, requested_at)
         VALUES ('bad', '2026-01-01T00:00:00Z'), ('good', '2026-01-01T00:01:00Z')"
    )
    .statement()
    .await?;
    let _http = client::fake()
        .prevent_stray_requests()
        .with("*/crates/bad", 500)
        .with("*/crates/good/owners", json!({"users":[]}))
        .with("https://index.crates.io/go/od/good", r#"{"vers":"1.0.0","deps":[],"yanked":false}"#)
        .with("*/crates/good", json!({
            "crate":{"name":"good","created_at":"2025-01-01T00:00:00Z","updated_at":"2026-01-02T00:00:00Z",
                     "downloads":42,"trustpub_only":false,"default_version":"1.0.0","num_versions":1},
            "categories":[], "keywords":[],
            "versions":[{"id":71,"num":"1.0.0","created_at":"2026-01-02T00:00:00Z","updated_at":"2026-01-02T00:00:00Z",
                         "yanked":false,"features":{},"downloads":10,"crate_size":42,"checksum":"aa","published_by":null}]
        }));
    app.job(RefreshCrates).await.assert_failed();
    assert_eq!(
        db::query!(
            "SELECT count(*) FROM crates_io.pending_crates WHERE name='bad' AND processed_at IS NULL"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default(),
        1
    );
    assert_eq!(
        db::query!(
            "SELECT count(*) FROM crates_io.pending_crates WHERE name='good' AND processed_at IS NOT NULL"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default(),
        1
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn download_archive_walks_backwards_and_skips_missing_days(
    app: Application,
) -> laravel::Result<()> {
    snapshot_at("2015-03-01T00:00:00Z").await?;
    db::query!(
        "INSERT INTO crates_io.sync_state (name, through_at)
         VALUES ('download-archive', '2014-12-01T00:00:00Z')"
    )
    .statement()
    .await?;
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
    let http = client::fake()
        .prevent_stray_requests()
        .with(
            "*/version-downloads/2014-11-30.csv",
            client::sequence()
                .push(500)
                .push("version_id,downloads\r\n\r\n70,12\r\n"),
        )
        .with("*/version-downloads/2014-11-*.csv", 404);
    app.job(RefreshDownloadArchive).await.assert_succeeded();
    http.assert_sent_count(21);
    app.assert_database_has(
        "crates_io.missing_download_days",
        json!({"date":"2014-11-29"}),
    )
    .await;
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
        Some("2014-11-11")
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn download_archive_without_cursor_starts_before_the_dump_window(
    app: Application,
) -> laravel::Result<()> {
    snapshot_at("2015-02-11T00:00:00Z").await?;
    let http = client::fake()
        .prevent_stray_requests()
        .with("*/version-downloads/2014-11-11.csv", 404);
    app.job(RefreshDownloadArchive).await.assert_succeeded();
    http.assert_sent_count(1);
    app.assert_database_has(
        "crates_io.sync_state",
        json!({"name":"download-archive","through_at":"2014-11-11 00:00:00+00"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app=create)]
async fn invalid_download_archive_does_not_advance_the_cursor(
    app: Application,
) -> laravel::Result<()> {
    snapshot_at("2015-02-11T00:00:00Z").await?;
    let _http = client::fake().prevent_stray_requests().with(
        "*/version-downloads/2014-11-11.csv",
        "version_id,downloads\n70,12\nbroken\n",
    );
    app.job(RefreshDownloadArchive).await.assert_failed();
    app.assert_database_count("crates_io.version_downloads", 0)
        .await;
    app.assert_database_missing("crates_io.sync_state", json!({"name":"download-archive"}))
        .await;
    Ok(())
}

#[laravel::test(app=create)]
async fn refresh_versions_drains_more_than_a_handful_of_crates(
    app: Application,
) -> laravel::Result<()> {
    snapshot().await?;
    let mut http = client::fake().prevent_stray_requests();
    for i in 0..12i32 {
        let name = format!("sample-{i:02}");
        let id = 100 + i;
        let version_id = 200 + i;
        db::query!(
            "INSERT INTO crates_io.crates (id,name,updated_at,created_at,trustpub_only)
             VALUES ({id}, {name}, '2026-01-01', '2025-01-01', false)"
        )
        .statement()
        .await?;
        db::query!(
            "INSERT INTO crates_io.versions (id,crate_id,num,num_no_build,updated_at,created_at,downloads,features,yanked,crate_size,categories,keywords,tar_sha256,pending_details)
             VALUES ({version_id},{id},'1.0.0','1.0.0','2026-01-01','2026-01-01',0,'{{}}'::jsonb,false,0,ARRAY[]::text[],ARRAY[]::text[],decode('aa','hex'),true)"
        )
        .statement()
        .await?;
        http = http.with(
            &format!("https://index.crates.io/sa/mp/{name}"),
            r#"{"vers":"1.0.0","deps":[],"yanked":false}"#,
        );
    }
    app.job(RefreshVersions).await.assert_succeeded();
    http.assert_sent_count(12);
    let pending: i64 = db::query!("SELECT count(*) FROM crates_io.versions WHERE pending_details")
        .scalar()
        .await?
        .unwrap_or_default();
    assert_eq!(pending, 0);
    app.assert_database_count("crates_io.index_files", 12).await;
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
    snapshot_at("2026-01-01T00:00:00Z").await
}

async fn snapshot_at(snapshot: &str) -> laravel::Result<()> {
    let metadata = json!({"timestamp": snapshot});
    db::query!("INSERT INTO crates_io.dump_import (snapshot_at, imported_at, metadata) VALUES ({snapshot}::timestamptz, now(), {metadata})")
        .statement().await?;
    Ok(())
}

#[laravel::test(app=create)]
async fn index_files_and_api_responses_are_stored_whole_without_nul_bytes(
    app: Application,
) -> laravel::Result<()> {
    snapshot().await?;
    db::query!(
        "INSERT INTO crates_io.pending_crates (name, requested_at) VALUES ('good', '2026-01-01T00:01:00Z')"
    )
    .statement()
    .await?;
    let first = json!({"name":"good","vers":"1.0.0","deps":[],"yanked":false,"pubtime":"2026-01-02T00:00:00Z",
                       "features2":{"extra":["dep:x"]},"v":2,"unknown":{"kept":true}});
    let second = json!({"name":"good","vers":"1.1.0","deps":[],"yanked":true,"unknown":"a\u{0}b"});
    let _http = client::fake()
        .prevent_stray_requests()
        .with("*/crates/good/owners", json!({"users":[]}))
        .with(
            "https://index.crates.io/go/od/good",
            format!("{first}\n{second}\n"),
        )
        .with("*/crates/good", json!({
            "crate":{"name":"good","description":"A\u{0} crate","created_at":"2025-01-01T00:00:00Z","updated_at":"2026-01-02T00:00:00Z",
                     "downloads":42,"trustpub_only":false,"default_version":"1.0.0","num_versions":1},
            "categories":[], "keywords":[],
            "versions":[{"id":71,"num":"1.0.0","created_at":"2026-01-02T00:00:00Z","updated_at":"2026-01-02T00:00:00Z",
                         "yanked":false,"features":{},"downloads":10,"crate_size":42,"checksum":"aa","published_by":null}]
        }));
    app.job(RefreshCrates).await.assert_succeeded();

    let mut stored = second.clone();
    stored["unknown"] = json!("ab");
    assert_eq!(
        db::query!("SELECT lines FROM crates_io.index_files WHERE path='go/od/good'")
            .scalar::<serde_json::Value>()
            .await?,
        Some(json!([first, stored]))
    );
    app.assert_database_has(
        "crates_io.crates",
        json!({"name":"good","description":"A crate"}),
    )
    .await;
    Ok(())
}
