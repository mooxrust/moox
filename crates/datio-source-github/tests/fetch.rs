use datio_source_github::{GithubProvider, jobs::QueueFetches};
use datio_source_repositories::{RepositoriesProvider, report};
use laravel::{http::client, testing::prelude::*};
use serde_json::json;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(RepositoriesProvider);
            providers.add(GithubProvider);
        })
        .with_config(datio_source_repositories::testing)
        .with_config(datio_source_github::testing)
        .refresh_database()
        .with_envs([
            ("REPOSITORIES_ENABLED", "true"),
            ("GITHUB_ENABLED", "true"),
            ("GITHUB_USER_AGENT", "Datio (mailto=fixtures@datio.local)"),
            ("QUEUE_CONNECTION", "sync"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .create()
}

#[laravel::test(app = create)]
async fn fetches_a_pending_github_order_and_stores_repository_fields(app: Application) {
    report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/framework",
        json!({
            "id": 123,
            "full_name": "laravel/framework",
            "html_url": "https://github.com/laravel/framework",
            "description": "The Laravel Framework.",
            "homepage": "https://laravel.com",
            "language": "PHP",
            "license": { "spdx_id": "MIT" },
            "default_branch": "master",
            "stargazers_count": 10,
            "forks_count": 2,
            "subscribers_count": 3,
            "open_issues_count": 4,
            "archived": false,
            "disabled": false,
            "fork": false,
            "pushed_at": "2026-12-01T00:00:00Z",
            "created_at": "2011-01-01T00:00:00Z",
            "updated_at": "2026-12-01T00:00:00Z"
        }),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "github.repositories",
        json!({
            "full_name": "laravel/framework",
            "stars": 10,
            "language": "PHP"
        }),
    )
    .await;
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/framework",
            "fetch_status": "fetched"
        }),
    )
    .await;
}

#[laravel::test(app = create)]
async fn skips_a_missing_github_repository(app: Application) {
    report("https://github.com/laravel/missing", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/missing",
        client::response().status(404),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/missing",
            "fetch_status": "skipped"
        }),
    )
    .await;
    app.assert_database_count("github.repositories", 0).await;
}
