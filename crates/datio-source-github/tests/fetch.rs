use datio_source_github::{GithubProvider, jobs::QueueFetches};
use datio_source_repositories::{RepositoriesProvider, report};
use laravel::{db, http::client, testing::prelude::*};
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

#[laravel::test(app = create)]
async fn stores_the_whole_response_and_the_owner_without_nul_bytes(app: Application) {
    report("https://github.com/jane/sample", "npm")
        .await
        .unwrap();
    let mut payload = repository_payload("jane/sample", 7);
    payload["description"] = json!("A\u{0} sample");
    payload["topics"] = json!(["php\u{0}"]);
    payload["owner"] =
        json!({"login": "jane", "id": 1, "type": "User", "avatar_url": "https://example.com/a"});
    payload["new_field"] = json!({"kept": true});
    payload["parent"] = json!({"full_name": "john/sample", "owner": {"login": "john"}});
    let _http = client::fake()
        .prevent_stray_requests()
        .with("https://api.github.com/repos/jane/sample", payload);
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "github.repositories",
        json!({"full_name": "jane/sample", "description": "A sample", "owner": "jane", "owner_id": 1, "owner_type": "User"}),
    )
    .await;
    let data = db::query!("SELECT data FROM github.repositories")
        .scalar::<serde_json::Value>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(data["topics"], json!(["php"]));
    assert_eq!(data["stargazers_count"], 10);
    assert_eq!(data["owner"]["avatar_url"], "https://example.com/a");
    assert_eq!(data["parent"]["full_name"], "john/sample");
    assert_eq!(data["new_field"], json!({"kept": true}));
}

#[laravel::test(app = create)]
async fn an_order_that_cannot_be_stored_does_not_block_others(app: Application) {
    db::query!("INSERT INTO repositories.orders (host, path, url, reported_from, due_at)
                VALUES ('github.com', 'a/broken', 'https://github.com/a/broken', 'npm', now() - interval '1 day')")
        .statement()
        .await
        .unwrap();
    let _http = client::fake()
        .prevent_stray_requests()
        .with(
            "https://api.github.com/repos/a/broken",
            json!({"full_name": "a/broken"}),
        )
        .with(
            "https://api.github.com/repos/a/good",
            repository_payload("a/good", 2),
        );
    assert!(QueueFetches.dispatch().await.is_err());
    report("https://github.com/a/good", "npm").await.unwrap();
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({"path": "a/good", "fetch_status": "fetched"}),
    )
    .await;
    app.assert_database_has(
        "repositories.orders",
        json!({"path": "a/broken", "fetch_status": "pending", "attempts": 1}),
    )
    .await;
}

#[laravel::test(app = create)]
async fn refreshes_a_repository_when_its_order_is_due_again(app: Application) {
    report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    db::query!(
        "UPDATE repositories.orders
         SET fetched_at = now() - interval '31 days', fetch_status = 'failed',
             due_at = now() - interval '1 day'"
    )
    .statement()
    .await
    .unwrap();
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/laravel/framework",
        repository_payload("laravel/framework", 123),
    );
    QueueFetches.dispatch().await.unwrap();
    app.assert_database_has(
        "repositories.orders",
        json!({"path": "laravel/framework", "fetch_status": "fetched"}),
    )
    .await;
    app.assert_database_count("github.repositories", 1).await;
}

#[laravel::test(app = create)]
async fn every_answer_is_kept_across_refreshes_and_errors(app: Application) {
    let _ = &app;
    report("https://github.com/a/sample", "npm").await.unwrap();
    let first = repository_payload("a/sample", 5);
    let mut second = first.clone();
    second["stargazers_count"] = json!(99);
    let blocked = json!({"message": "Repository access blocked", "block": {"reason": "dmca"}});
    let _http = client::fake().prevent_stray_requests().with(
        "https://api.github.com/repos/a/sample",
        client::sequence()
            .push(first.clone())
            .push(second.clone())
            .push(client::response().status(451).json(blocked.clone()))
            .push(client::response().status(502).body("Bad\u{0} gateway")),
    );
    for succeeds in [true, true, true, false] {
        db::query!("UPDATE repositories.orders SET due_at = now()")
            .statement()
            .await
            .unwrap();
        assert_eq!(QueueFetches.dispatch().await.is_ok(), succeeds);
    }
    let kept = db::query!(
        "SELECT jsonb_agg(jsonb_build_array(status, body) ORDER BY id) FROM github.responses"
    )
    .scalar::<serde_json::Value>()
    .await
    .unwrap();
    assert_eq!(
        kept,
        Some(json!([
            [200, first],
            [200, second],
            [451, blocked],
            [502, "Bad gateway"]
        ]))
    );
    let stars = db::query!("SELECT stars FROM github.repositories")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(stars, Some(99));
}
