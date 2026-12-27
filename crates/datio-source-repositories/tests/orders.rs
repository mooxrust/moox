use datio_source_repositories::{RepositoriesProvider, parse_repository_url, pending, report};
use laravel::testing::prelude::*;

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
    let parsed = parse_repository_url("git@github.com:Laravel/Framework.git").unwrap();
    assert_eq!(parsed.host, "github.com");
    assert_eq!(parsed.path, "laravel/framework");
    assert_eq!(parsed.url, "https://github.com/laravel/framework");
    assert!(parse_repository_url("https://example.com").is_none());
}

#[laravel::test(app = create)]
async fn reports_unique_orders_and_lists_pending_github_rows(app: Application) {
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
    let pending = pending("github.com", 10).await.unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].path, "laravel/framework");
    app.assert_database_count("repositories.orders", 2).await;
}
