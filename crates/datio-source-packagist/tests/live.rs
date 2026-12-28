use datio_source_packagist::{
    PackagistProvider,
    client::{Packagist, expand},
};
use laravel::testing::prelude::*;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|p| {
            p.add(datio_source_repositories::RepositoriesProvider);
            p.add(PackagistProvider);
        })
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .create()
}

#[laravel::test(app=create)]
#[ignore = "requires an operator contact; sends real requests"]
async fn live_operations(app: Application) -> laravel::Result<()> {
    let c = app.resolve::<Packagist>().await;
    let n = "psr/log";
    for (v, t) in [
        (None, None),
        (Some("psr"), None),
        (None, Some("composer-plugin")),
    ] {
        assert!(c.list(v, t, &[]).await?["packageNames"].is_array());
    }
    for fields in [
        vec!["type"],
        vec!["repository"],
        vec!["abandoned"],
        vec!["type", "repository", "abandoned"],
    ] {
        let response = c.list(Some("psr"), Some("library"), &fields).await?;
        assert!(response["package"].is_object() || response["packages"].is_object());
    }
    let popular = c.popular(1, 2).await?;
    assert!(
        c.next_page(popular["next"].as_str().unwrap(), "/explore/popular.json")
            .await?["packages"]
            .is_array()
    );
    let search = c.search("log", "psr-3", "library", 1, 2).await?;
    assert!(
        c.next_page(search["next"].as_str().unwrap(), "/search.json")
            .await?["results"]
            .is_array()
    );
    let details = c.details(n).await?.expect("details");
    assert!(
        c.details("swiftmailer/swiftmailer")
            .await?
            .expect("abandoned details")["package"]["abandoned"]
            .is_string()
    );
    for dev in [false, true] {
        let r = c.metadata(n, dev, None).await?;
        let rows = expand(&r.body, n)?;
        assert!(!rows.is_empty());
        for row in rows {
            let v = row["version"].as_str().unwrap();
            let original = &details["package"]["versions"][v];
            if !original.is_null() {
                assert_eq!(row["source"], original["source"]);
            }
        }
        assert_eq!(
            c.metadata(n, dev, Some(r.modified.as_deref().unwrap()))
                .await?
                .status,
            304
        );
    }
    assert!(c.stats(n).await?["downloads"].is_object());
    let first = c.dependents(n, None, "none").await?;
    assert!(
        c.next_page(
            first["next"].as_str().unwrap(),
            "/packages/psr/log/dependents.json"
        )
        .await?["packages"]
            .is_array()
    );
    for r in ["require", "require-dev"] {
        assert!(c.dependents(n, Some(r), "downloads").await?["packages"].is_array());
    }
    let stamp = c.changes(None).await?["timestamp"].as_i64().unwrap();
    assert!(c.changes(Some(stamp)).await?["actions"].is_array());
    assert!(c.global().await?["totals"].is_object());
    assert!(
        c.advisories(&["laravel/framework", "pkg:composer/symfony/console", n])
            .await?["advisories"]
            .is_object()
    );
    assert!(
        c.updated(stamp / 10000 - 86400)
            .await?
            .get("advisories")
            .is_some()
    );
    Ok(())
}
