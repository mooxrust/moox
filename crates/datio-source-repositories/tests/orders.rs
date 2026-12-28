use datio_source_repositories::{
    RepositoriesProvider, mark_failed, mark_fetched, mark_skipped, parse_repository_url, report,
    report_first, take_due,
};
use laravel::{db, testing::prelude::*};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(RepositoriesProvider);
        })
        .with_config(datio_source_repositories::testing)
        .refresh_database()
        .with_envs([
            ("REPOSITORIES_ENABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .create()
}

#[test]
fn parses_common_github_repository_urls() {
    let cases = [
        "git@github.com:Laravel/Framework.git",
        "git://github.com/Laravel/Framework.git",
        "git+ssh://git@github.com/Laravel/Framework.git",
        "ssh://git@github.com/Laravel/Framework.git",
        "https://www.github.com/Laravel/Framework",
        "github:Laravel/Framework",
        "Laravel/Framework",
    ];
    for raw in cases {
        let parsed = parse_repository_url(raw).unwrap();
        assert_eq!(parsed.host, "github.com");
        assert_eq!(parsed.path, "laravel/framework");
        assert_eq!(parsed.url, "https://github.com/laravel/framework");
    }
    let gitlab = parse_repository_url("https://gitlab.com/group/sub/project/-/tree/main").unwrap();
    assert_eq!(gitlab.host, "gitlab.com");
    assert_eq!(gitlab.path, "group/sub/project");
    assert_eq!(gitlab.url, "https://gitlab.com/group/sub/project");
    let shorthand = parse_repository_url("gitlab:group/sub/project").unwrap();
    assert_eq!(shorthand.path, "group/sub/project");
    assert!(parse_repository_url("https://example.com").is_none());
    assert!(parse_repository_url("@scope/pkg").is_none());
}

#[laravel::test(app = create)]
async fn reports_unique_orders_and_takes_due_github_rows(app: Application) {
    let first = report("https://github.com/laravel/framework", "packagist")
        .await
        .unwrap();
    let second = report("git@github.com:laravel/framework.git", "npm")
        .await
        .unwrap();
    assert_eq!(first, second);
    report("https://gitlab.com/gitlab-org/gitlab", "go")
        .await
        .unwrap();
    let due = take_due("github.com", 10).await.unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].path, "laravel/framework");
    app.assert_database_count("repositories.orders", 2).await;
    report("https://github.com/laravel/framework", "npm")
        .await
        .unwrap();
    let sources = db::query!(
        "SELECT string_agg(source, ',' ORDER BY source) FROM repositories.order_sources
         WHERE order_id = {first}"
    )
    .scalar::<String>()
    .await
    .unwrap();
    assert_eq!(sources.as_deref(), Some("npm,packagist"));
}

async fn shift_due(hours: i32) {
    db::query!("UPDATE repositories.orders SET due_at = due_at - {hours} * interval '1 hour'")
        .statement()
        .await
        .unwrap();
}

#[laravel::test(app = create)]
async fn an_order_without_a_result_backs_off(app: Application) {
    let _ = &app;
    report("https://github.com/a/broken", "npm").await.unwrap();
    assert_eq!(take_due("github.com", 1).await.unwrap().len(), 1);
    report("https://github.com/a/next", "npm").await.unwrap();
    let next = take_due("github.com", 1).await.unwrap();
    assert_eq!(next[0].path, "a/next");
    mark_fetched(next[0].id).await.unwrap();

    shift_due(1).await;
    assert_eq!(
        take_due("github.com", 10).await.unwrap()[0].path,
        "a/broken"
    );
    shift_due(1).await;
    assert!(take_due("github.com", 10).await.unwrap().is_empty());
    shift_due(1).await;
    assert_eq!(
        take_due("github.com", 10).await.unwrap()[0].path,
        "a/broken"
    );
}

#[laravel::test(app = create)]
async fn every_result_becomes_due_again_after_thirty_days(app: Application) {
    let _ = &app;
    for path in ["a/fetched", "a/skipped", "a/failed"] {
        report(&format!("https://github.com/{path}"), "npm")
            .await
            .unwrap();
    }
    for order in take_due("github.com", 10).await.unwrap() {
        match order.path.as_str() {
            "a/fetched" => mark_fetched(order.id).await,
            "a/skipped" => mark_skipped(order.id).await,
            _ => mark_failed(order.id).await,
        }
        .unwrap();
    }
    shift_due(29 * 24).await;
    report("https://github.com/a/fetched", "go").await.unwrap();
    assert!(take_due("github.com", 10).await.unwrap().is_empty());
    shift_due(2 * 24).await;
    assert_eq!(take_due("github.com", 10).await.unwrap().len(), 3);
}

#[laravel::test(app = create)]
async fn takes_orders_in_the_sequence_they_became_due(app: Application) {
    let _ = &app;
    for number in 0..20 {
        report(&format!("https://github.com/a/r{number}"), "npm")
            .await
            .unwrap();
    }
    db::query!("UPDATE repositories.orders SET due_at = now() - id * interval '1 minute'")
        .statement()
        .await
        .unwrap();
    let paths: Vec<String> = take_due("github.com", 20)
        .await
        .unwrap()
        .into_iter()
        .map(|order| order.path)
        .collect();
    let expected: Vec<String> = (0..20).rev().map(|number| format!("a/r{number}")).collect();
    assert_eq!(paths, expected);
}

#[laravel::test(app = create)]
async fn priority_goes_first_and_is_never_lowered(app: Application) {
    let _ = &app;
    for path in ["a/old", "a/raised", "a/later"] {
        report(&format!("https://github.com/{path}"), "npm")
            .await
            .unwrap();
    }
    report_first("https://github.com/a/raised", "packagist")
        .await
        .unwrap();
    report("https://github.com/a/raised", "npm").await.unwrap();
    report_first("https://github.com/a/new", "packagist")
        .await
        .unwrap();
    db::query!(
        "UPDATE repositories.orders SET due_at = now() - interval '1 day' WHERE priority = 0"
    )
    .statement()
    .await
    .unwrap();
    let paths: Vec<String> = take_due("github.com", 10)
        .await
        .unwrap()
        .into_iter()
        .map(|order| order.path)
        .collect();
    assert_eq!(paths, ["a/raised", "a/new", "a/old", "a/later"]);
}
