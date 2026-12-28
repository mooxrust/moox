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
            ("GITHUB_TOKEN", "test-token"),
            ("QUEUE_CONNECTION", "sync"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .create()
}

fn repository_payload(full_name: &str, github_id: i64) -> serde_json::Value {
    json!({
        "id": github_id,
        "full_name": full_name,
        "html_url": format!("https://github.com/{full_name}"),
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
    })
}

#[laravel::test(app = create)]
async fn fetches_a_pending_github_order_and_stores_repository_fields(app: Application) {
    report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/framework",
        repository_payload("laravel/framework", 123),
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
    app.assert_database_count("github.order_links", 1).await;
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

#[laravel::test(app = create)]
async fn marks_a_permanent_github_error_failed(app: Application) {
    report("https://github.com/laravel/blocked", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/blocked",
        client::response().status(451),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/blocked",
            "fetch_status": "failed"
        }),
    )
    .await;
}

#[laravel::test(app = create)]
async fn pauses_after_a_github_rate_limit(app: Application) {
    report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    report("https://github.com/laravel/octane", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/framework",
        client::response()
            .status(429)
            .header("Retry-After", "600")
            .header("X-RateLimit-Remaining", "0"),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/framework",
            "fetch_status": "pending"
        }),
    )
    .await;
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_count("github.repositories", 0).await;
}

#[laravel::test(app = create)]
async fn pauses_after_a_secondary_github_rate_limit(app: Application) {
    report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/framework",
        client::response()
            .status(403)
            .header("X-RateLimit-Remaining", "42")
            .json(json!({
                "message": "You have exceeded a secondary rate limit"
            })),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/framework",
            "fetch_status": "pending"
        }),
    )
    .await;
    app.assert_database_count("github.repositories", 0).await;
}

#[laravel::test(app = create)]
async fn marks_a_blocked_github_repository_failed(app: Application) {
    report("https://github.com/laravel/blocked", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/blocked",
        client::response()
            .status(403)
            .header("X-RateLimit-Remaining", "42")
            .json(json!({
                "message": "Repository access blocked"
            })),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/blocked",
            "fetch_status": "failed"
        }),
    )
    .await;
}

#[laravel::test(app = create)]
async fn pauses_after_github_authentication_fails(app: Application) {
    report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    report("https://github.com/laravel/octane", "packagist")
        .await
        .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/framework",
        client::response().status(401),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/framework",
            "fetch_status": "pending"
        }),
    )
    .await;
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_count("github.repositories", 0).await;
}

#[laravel::test(app = create)]
async fn keeps_one_github_row_when_a_repository_was_renamed(app: Application) {
    report("https://github.com/laravel/old-name", "packagist")
        .await
        .unwrap();
    report("https://github.com/laravel/framework", "npm")
        .await
        .unwrap();
    let payload = repository_payload("laravel/framework", 123);
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "https://api.github.com/repos/laravel/old-name",
            payload.clone(),
        )
        .with("https://api.github.com/repos/laravel/framework", payload);
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_count("github.repositories", 1).await;
    app.assert_database_count("github.order_links", 2).await;
    app.assert_database_has(
        "repositories.orders",
        json!({
            "path": "laravel/old-name",
            "fetch_status": "fetched"
        }),
    )
    .await;
}
