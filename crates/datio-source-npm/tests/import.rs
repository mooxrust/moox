use datio_source_npm::{
    NpmProvider, catalog,
    jobs::{DiscoverPackages, FetchPackages, RefreshDownloads},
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
                "repository":{"type":"git","url":"git+https://github.com/fixture/sample.git"},
                "dist-tags":{"latest":"1.0.0"},"maintainers":[{"name":"maintainer","email":"unused@example.com"}],
                "versions":{"1.0.0":{"dependencies":{"example":"^2"},"dist":{"integrity":"sha512-fixture"}}},
                "time":{"1.0.0":"2026-01-02T03:04:05.000Z"}
            }),
        )
        .with(
            "*/downloads/point/last-day/%40fixture%2Fsample",
            json!({
                "package":"@fixture/sample","downloads":34,"start":"2026-01-07","end":"2026-01-07"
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
    app.assert_database_has(
        "repositories.orders",
        json!({
            "host": "github.com",
            "path": "fixture/sample",
            "reported_from": "npm"
        }),
    )
    .await;
    assert_eq!(
        db::query!("SELECT downloads FROM npm_registry.package_downloads WHERE date='2026-01-07'")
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

#[laravel::test(app=create)]
async fn packages_without_download_statistics_are_checked_off_instead_of_failing(
    app: Application,
) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "*/_changes?since=0&limit=1000",
            json!({"last_seq":3,"results":[{"id":"momo-ui","seq":3}]}),
        )
        .with(
            "registry.npmjs.org/momo-ui",
            json!({
                "name":"momo-ui",
                "versions":{"1.0.0":{"name":"momo-ui","version":"1.0.0"}},
                "time":{"1.0.0":"2026-01-02T03:04:05.000Z"}
            }),
        )
        .with(
            "api.npmjs.org/downloads/point/last-day/momo-ui",
            client::response().status(404),
        );

    app.job(DiscoverPackages).await.assert_succeeded();
    app.job(FetchPackages).await.assert_succeeded();
    app.job(RefreshDownloads).await.assert_succeeded();
    assert_eq!(
        db::query!(
            "SELECT downloads_checked_at IS NOT NULL FROM npm_registry.packages WHERE name='momo-ui'"
        )
        .scalar::<bool>()
        .await?,
        Some(true)
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn a_rate_limited_download_run_ends_without_failing(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO npm_registry.packages (name, sequence, refreshed_at)
         VALUES ('rate-limited-ui', 1, now())"
    )
    .statement()
    .await?;
    let _http = client::fake().prevent_stray_requests().with(
        "api.npmjs.org/downloads/point/last-day/rate-limited-ui",
        client::response().status(429),
    );

    // A rate limit means "come back later", not that the job failed: the
    // package must stay due instead of being checked off or retried.
    app.job(RefreshDownloads).await.assert_succeeded();
    assert_eq!(
        db::query!(
            "SELECT downloads_checked_at IS NULL FROM npm_registry.packages WHERE name='rate-limited-ui'"
        )
        .scalar::<bool>()
        .await?,
        Some(true)
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn a_renamed_package_defers_without_discarding_the_rest_of_the_batch(
    app: Application,
) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO npm_registry.packages (name, sequence)
         VALUES ('renamed-old-name', 1), ('healthy-sibling', 2)"
    )
    .statement()
    .await?;
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "registry.npmjs.org/renamed-old-name",
            json!({
                "_id":"renamed-old-name","name":"renamed-new-name",
                "versions":{"1.0.0":{"name":"renamed-new-name","version":"1.0.0"}},
                "time":{"1.0.0":"2026-01-02T03:04:05.000Z"}
            }),
        )
        .with(
            "registry.npmjs.org/healthy-sibling",
            json!({
                "name":"healthy-sibling","description":"A healthy sibling",
                "dist-tags":{"latest":"1.0.0"},
                "versions":{"1.0.0":{"name":"healthy-sibling","version":"1.0.0"}},
                "time":{"1.0.0":"2026-01-02T03:04:05.000Z"}
            }),
        );

    // The renamed package keeps the batch running: the healthy sibling is
    // saved, the renamed one is deferred, and the job reports the failure.
    app.job(FetchPackages).await.assert_failed();
    assert_eq!(
        db::query!(
            "SELECT details_pending FROM npm_registry.packages WHERE name='healthy-sibling'"
        )
        .scalar::<bool>()
        .await?,
        Some(false)
    );
    assert_eq!(
        db::query!(
            "SELECT refreshed_at IS NOT NULL FROM npm_registry.packages WHERE name='healthy-sibling'"
        )
        .scalar::<bool>()
        .await?,
        Some(true)
    );
    assert_eq!(
        db::query!(
            "SELECT details_pending FROM npm_registry.packages WHERE name='renamed-old-name'"
        )
        .scalar::<bool>()
        .await?,
        Some(true)
    );
    assert_eq!(
        db::query!(
            "SELECT details_after > now() FROM npm_registry.packages WHERE name='renamed-old-name'"
        )
        .scalar::<bool>()
        .await?,
        Some(true)
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn downloads_are_read_daily_for_busy_packages_and_rarely_for_the_tail(
    app: Application,
) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO npm_registry.packages (name, sequence, refreshed_at, downloads, downloads_checked_at)
         VALUES ('busy-today', 1, now(), 5000, now()),
                ('busy-yesterday', 2, now(), 5000, now() - interval '2 days'),
                ('quiet-recently-read', 3, now(), 3, now() - interval '2 days')"
    )
    .statement()
    .await?;
    // Only the busy package that has not been read since UTC midnight is due;
    // a stray request for either of the others fails the job.
    let _http = client::fake().prevent_stray_requests().with(
        "api.npmjs.org/downloads/point/last-day/busy-yesterday",
        json!({
            "package":"busy-yesterday","downloads":5100,"start":"2026-01-07","end":"2026-01-07"
        }),
    );

    app.job(RefreshDownloads).await.assert_succeeded();
    assert_eq!(
        db::query!("SELECT downloads FROM npm_registry.packages WHERE name='busy-yesterday'")
            .scalar::<i64>()
            .await?,
        Some(5100)
    );
    app.assert_database_count("npm_registry.package_downloads", 1)
        .await;
    Ok(())
}

#[laravel::test(app=create)]
async fn a_changed_package_does_not_reopen_the_initialization(
    app: Application,
) -> laravel::Result<()> {
    db::query!("UPDATE npm_registry.sync_state SET sequence=1, caught_up=true, last_poll_at=now()")
        .statement()
        .await?;
    db::query!(
        "INSERT INTO npm_registry.packages (name, sequence) VALUES ('first', 1), ('broken', 1)"
    )
    .statement()
    .await?;
    assert_eq!(mode().await?, Mode::Initializing);
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "registry.npmjs.org/first",
            json!({"name":"first","versions":{"1.0.0":{"version":"1.0.0"}}}),
        )
        .with("registry.npmjs.org/broken", json!({"name":"other"}));
    // The broken package is tried once and deferred. It must not keep the source initializing.
    app.job(FetchPackages).await.assert_failed();

    db::query!("UPDATE npm_registry.packages SET details_pending=true, details_after='-infinity'")
        .statement()
        .await?;
    laravel::cache::forget("npm:catalog").await?;
    assert!(catalog().await?.finalized_at.is_some());
    assert_ne!(mode().await?, Mode::Initializing);
    Ok(())
}

#[laravel::test(app=create)]
async fn an_unfetched_package_keeps_the_source_initializing(
    app: Application,
) -> laravel::Result<()> {
    db::query!(
        "UPDATE npm_registry.sync_state SET sequence=1, caught_up=false, last_poll_at=now()"
    )
    .statement()
    .await?;
    app.job(FetchPackages).await.assert_succeeded();
    assert!(catalog().await?.finalized_at.is_none());
    Ok(())
}
