use datio_source_packagist::{
    PackagistProvider, Settings,
    client::{Packagist, expand},
};
use datio_source_packagist::{jobs::*, models::*};
use laravel::db;
use laravel::{http::client, testing::prelude::*};
use serde_json::{Value, json};
fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|p| {
            p.add(datio_source_repositories::RepositoriesProvider);
            p.add(PackagistProvider);
        })
        .with_config(datio_source_packagist::testing)
        .refresh_database()
        .with_envs([
            (
                "PACKAGIST_USER_AGENT",
                "Datio (mailto=fixtures@datio.local)",
            ),
            ("PACKAGIST_USERNAME", "test"),
            ("PACKAGIST_API_KEY", "fake"),
            ("PACKAGIST_ENABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .create()
}
fn examples() -> Value {
    serde_json::from_str(include_str!("fixtures/examples.json")).unwrap()
}
#[laravel::test(app=create)]
async fn commands(app: Application) {
    let queue = laravel::queue::fake();
    let http = client::fake();
    for args in [
        "discover",
        "import-all",
        "import psr/log",
        "metadata psr/log",
        "metadata psr/log --dev",
        "sync",
        "statistics",
        "advisories",
        "advisories psr/log pkg:composer/monolog/monolog",
        "dependents",
        "popular",
    ] {
        app.command(&format!("packagist:{args}"))
            .await
            .assert_successful();
    }
    queue.assert_pushed_times::<DiscoverPackages>(2);
    queue.assert_pushed::<FetchPackage>();
    queue.assert_pushed::<FetchPackageMetadata>();
    queue.assert_pushed::<FetchPackageDevelopmentMetadata>();
    queue.assert_pushed::<SyncChanges>();
    queue.assert_pushed::<FetchGlobalStatistics>();
    queue.assert_pushed_times::<FetchSecurityAdvisories>(2);
    queue.assert_pushed::<DeriveDependents>();
    queue.assert_pushed::<FetchPopularPackages>();
    http.assert_nothing_sent();
}
fn disabled() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|p| {
            p.add(datio_source_repositories::RepositoriesProvider);
            p.add(PackagistProvider);
        })
        .with_envs([
            ("PACKAGIST_ENABLED", "false"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
        ])
        .with_config(datio_source_packagist::testing)
        .refresh_database()
        .create()
}
#[laravel::test(app=disabled)]
async fn disabled_source(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let queue = laravel::queue::fake();
    app.command("packagist:discover").await.assert_failed();
    queue.assert_nothing_pushed();
    db::query!("insert into packagist.packages(name,vendor,package_name,abandoned) values('swiftmailer/swiftmailer','swiftmailer','swiftmailer',true)").statement().await?;
    app.job(SyncChanges).await.assert_succeeded();
    app.job(FetchGlobalStatistics).await.assert_succeeded();
    http.assert_nothing_sent();
    Ok(())
}
async fn populate(app: &Application) -> laravel::Result<()> {
    let f = examples();
    let _http = client::fake()
        .with("*/packages/list.json*", f["list"].clone())
        .with(
            "*changes.json",
            client::response().status(400).json(&f["initial"]),
        )
        .with("*/packages/psr/log.json", f["details"].clone())
        .with("*/packages/monolog/monolog.json", f["details"].clone())
        .with("*/p2/psr/log.json", f["stable"].clone())
        .with(
            "*/p2/psr/log~dev.json",
            client::response()
                .json(&f["dev"])
                .header("Last-Modified", "Fri, 01 Mar 2024 12:00:00 GMT"),
        )
        .with("*/statistics.json", f["global"].clone())
        .with("*/explore/popular.json*", f["popular"].clone())
        .with("*/api/security-advisories/*", f["security"].clone());
    let n = || "psr/log".to_owned();
    app.job(DiscoverPackages {
        full: false,
        revalidate: false,
        after: None,
    })
    .await
    .assert_succeeded();
    app.job(FetchPopularPackages { page: 1 })
        .await
        .assert_succeeded();
    app.job(FetchPackageMetadata {
        name: n(),
        minimum: None,
    })
    .await
    .assert_succeeded();
    app.job(FetchPackageDevelopmentMetadata {
        name: n(),
        minimum: None,
    })
    .await
    .assert_succeeded();
    app.job(FetchPackage { name: n() }).await.assert_succeeded();
    app.job(DeriveDependents).await.assert_succeeded();
    app.job(FetchSecurityAdvisories {
        names: vec![n(), "monolog/monolog".into()],
    })
    .await
    .assert_succeeded();
    app.job(FetchGlobalStatistics).await.assert_succeeded();
    Ok(())
}
#[laravel::test(app=create)]
async fn acquisition(app: Application) -> laravel::Result<()> {
    populate(&app).await?;
    let first = Version::query()
        .filter(Version::version.eq("3.0.2"))
        .first_or_fail()
        .await?;
    populate(&app).await?;
    let p = Package::query()
        .filter(Package::name.eq("psr/log"))
        .first_or_fail()
        .await?;
    assert!(p.advisory_checked_at.is_some());
    assert_eq!(p.downloads_total, Some(9007199254740993));
    assert_eq!(p.versions().get().await?.len(), 3);
    assert_eq!(p.maintainers().get().await?.len(), 1);
    assert_eq!(p.downloads().get().await?.len(), 0);
    assert_eq!(first.dependencies().get().await?.len(), 2);
    assert_eq!(first.authors().get().await?.len(), 1);
    assert_eq!(first.keywords().get().await?[0].name, "log");
    assert_eq!(first.licenses().get().await?[0].name, "MIT");
    assert_eq!(Statistic::query().get().await?.len(), 1);
    assert_eq!(SecurityAdvisory::query().get().await?.len(), 1);
    let f = examples();
    let _http = client::fake()
        .with("*changes.json?*", f["changes"].clone())
        .with("*~dev.json", client::response().status(304));
    app.job(SyncChanges).await.assert_succeeded();
    assert!(
        Package::query()
            .filter(Package::name.eq("monolog/monolog"))
            .first_or_fail()
            .await?
            .deleted_at
            .is_some()
    );
    assert_eq!(
        db::query!("select cursor from packagist.sync_state where name='changes'")
            .scalar::<i64>()
            .await?,
        Some(16142649540000)
    );
    Ok(())
}
#[laravel::test(app=create)]
async fn resync_and_batching(app: Application) -> laravel::Result<()> {
    let f = examples();
    let queue = laravel::queue::fake();
    let http=client::fake()
 .with("*changes.json?*",serde_json::json!({"timestamp":16142649540000_i64,"actions":[{"type":"resync","package":"*","time":1614264954}]}))
 .with("*changes.json",client::response().status(400).json(&f["initial"]))
 .with("*list.json*",f["fields"].clone());
    app.job(DiscoverPackages {
        full: false,
        revalidate: false,
        after: None,
    })
    .await
    .assert_succeeded();
    assert!(http.sent()[0].url().ends_with("/metadata/changes.json"));
    app.job(SyncChanges).await.assert_succeeded();
    queue.assert_pushed_where::<DiscoverPackages>(|j| j.job().revalidate);
    app.job(DiscoverPackages {
        full: false,
        revalidate: true,
        after: None,
    })
    .await
    .assert_succeeded();
    queue.assert_pushed_times::<FetchPackageMetadata>(2);
    queue.assert_pushed_times::<FetchPackageDevelopmentMetadata>(2);
    Ok(())
}
#[laravel::test(app=create)]
async fn version_metadata_preserves_free_text_and_custom_license_links(
    app: Application,
) -> laravel::Result<()> {
    let mut details = examples()["details"].clone();
    let extra = serde_json::json!({
        "suggest": ["vendor/other", "PHP GD extension is necessary"],
        "license": {"custom":"https://example.org/LICENSE"}
    });
    details["package"]["versions"] = serde_json::json!({"1.0": extra});
    let _http = client::fake().with("*packages/psr/log.json", details.clone());
    app.job(FetchPackage {
        name: "psr/log".into(),
    })
    .await
    .assert_succeeded();
    let data = db::query!("select data from packagist.versions where version='1.0'")
        .scalar::<Value>()
        .await?
        .unwrap();
    assert_eq!(data["suggest"], extra["suggest"]);
    assert_eq!(data["license"], extra["license"]);
    drop(_http);
    details["package"]["versions"]["1.0"] = serde_json::json!({
        "suggest": {"vendor/other":"Optional"}, "license":["MIT"]
    });
    let _again = client::fake().with("*packages/psr/log.json", details);
    app.job(FetchPackage {
        name: "psr/log".into(),
    })
    .await
    .assert_succeeded();
    let data = db::query!("select data from packagist.versions where version='1.0'")
        .scalar::<Value>()
        .await?
        .unwrap();
    assert!(data.get("suggest").is_none() && data.get("license").is_none());
    app.assert_database_count("packagist.dependencies", 1).await;
    app.assert_database_count("packagist.version_license", 1)
        .await;
    Ok(())
}

#[laravel::test(app=create)]
async fn packages_without_versions_or_maintainers_are_stored_and_nul_is_stripped(
    app: Application,
) -> laravel::Result<()> {
    let mut f = examples();
    f["details"]["package"]["versions"] = serde_json::json!([]);
    f["details"]["package"]["maintainers"] = serde_json::json!([]);
    f["details"]["package"]["description"] = serde_json::json!("clean\u{0000}ed");
    let _http = client::fake().with("*packages/psr/log.json", f["details"].clone());
    app.job(FetchPackage {
        name: "psr/log".into(),
    })
    .await
    .assert_succeeded();
    let package = Package::query()
        .filter(Package::name.eq("psr/log"))
        .first_or_fail()
        .await?;
    assert_eq!(package.description.as_deref(), Some("cleaned"));
    assert!(package.versions().get().await?.is_empty());
    let mut sparse = examples()["details"].clone();
    let version = sparse["package"]["versions"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .next()
        .unwrap();
    version["authors"] = serde_json::json!([[]]);
    version["license"] = serde_json::json!([""]);
    version["keywords"] = serde_json::json!([""]);
    let _again = client::fake().with("*packages/psr/log.json", sparse);
    app.job(FetchPackage {
        name: "psr/log".into(),
    })
    .await
    .assert_succeeded();
    assert!(!package.versions().get().await?.is_empty());
    app.assert_database_has("packagist.packages", serde_json::json!({"name":"psr/log"}))
        .await;
    assert!(
        db::query!(
            "select details_fetched_at is not null from packagist.packages where name='psr/log'"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false)
    );
    Ok(())
}

#[laravel::test(app=create)]
async fn incomplete_responses(app: Application) -> laravel::Result<()> {
    let mut f = examples();
    f["details"]["package"]["maintainers"] = serde_json::json!([{}]);
    let http = client::fake()
        .with("*packages/psr/log.json", f["details"].clone())
        .with("*packages/psr/missing.json", 404)
        .with("*list.json*", f["fields"].clone())
        .with("*changes.json", f["initial"].clone())
        .with("*security-advisories/*", f["security"].clone());
    app.job(DiscoverPackages {
        full: false,
        revalidate: false,
        after: None,
    })
    .await
    .assert_succeeded();
    let abandoned = Package::query()
        .filter(Package::abandoned.eq(true))
        .first_or_fail()
        .await?;
    assert_eq!(
        abandoned.replacement_package.as_deref(),
        Some("symfony/mailer")
    );
    assert!(
        FetchPackage {
            name: "psr/log".into()
        }
        .handle()
        .await
        .is_err()
    );
    FetchPackage {
        name: "psr/missing".into(),
    }
    .handle()
    .await?;
    let current = Package::query()
        .filter(Package::name.eq("psr/log"))
        .first_or_fail()
        .await?;
    assert!(current.description.is_none());
    assert!(current.versions().get().await?.is_empty());
    app.job(FetchSecurityAdvisories { names: vec![] })
        .await
        .assert_succeeded();
    app.job(FetchSecurityAdvisories { names: vec![] })
        .await
        .assert_succeeded();
    assert_eq!(SecurityAdvisory::query().get().await?.len(), 1);
    http.assert_sent(|r| r.url().contains("updatedSince=0"));
    http.assert_sent(|r| r.url().contains("updatedSince=") && !r.url().ends_with("=0"));
    Ok(())
}
#[laravel::test(app=create)]
async fn conditional_metadata_and_retry_after(app: Application) -> laravel::Result<()> {
    let f = examples();
    let date = "Fri, 01 Mar 2024 12:00:00 GMT";
    let http = client::fake()
        .with(
            "*/p2/psr/log.json",
            client::sequence()
                .push(
                    client::response()
                        .header("Last-Modified", date)
                        .json(&f["stable"]),
                )
                .push(304),
        )
        .with(
            "*/statistics.json",
            client::sequence()
                .push(client::response().status(429).header("Retry-After", "600"))
                .push(f["global"].clone()),
        );
    for _ in 0..2 {
        app.job(FetchPackageMetadata {
            name: "psr/log".into(),
            minimum: None,
        })
        .await
        .assert_succeeded();
    }
    http.assert_sent(|r| r.has_header("If-Modified-Since", date));
    assert_eq!(Version::query().get().await?.len(), 2);
    assert!(app.resolve::<Packagist>().await.global().await.is_err());
    http.assert_sent_count(3);
    Ok(())
}
#[laravel::test(app=create)]
async fn failures_and_retries(app: Application) -> laravel::Result<()> {
    let f = examples();
    let _http = client::fake()
        .with(
            "*statistics.json",
            client::sequence()
                .push(429)
                .push(503)
                .push(f["global"].clone()),
        )
        .with(
            "*psr/log.json",
            client::response()
                .header("Last-Modified", "Thu, 01 Jan 1970 00:00:00 GMT")
                .json(&f["stable"]),
        );
    let c = app.resolve::<Packagist>().await;
    assert_eq!(c.global().await?, f["global"]);
    c.metadata("psr/log", false, None).await?;
    assert!(
        FetchPackageMetadata {
            name: "psr/log".into(),
            minimum: Some(1)
        }
        .handle()
        .await
        .is_err()
    );
    assert!(Package::query().get().await?.is_empty());
    Ok(())
}
#[laravel::test(app=create)]
async fn relationships(_app: Application) -> laravel::Result<()> {
    use datio_source_packagist::models::*;
    use laravel::db;
    db::query!("insert into packagist.packages(name,vendor,package_name,type) values('psr/log','psr','log','library')")
        .statement()
        .await?;
    db::query!("insert into packagist.versions(package_id,version) select id,'dev-main' from packagist.packages")
        .statement()
        .await?;
    let p = Package::query().first_or_fail().await?;
    assert_eq!(p.r#type.as_deref(), Some("library"));
    assert_eq!(p.versions().get().await?[0].version, "dev-main");
    assert!(p.maintainers().get().await?.is_empty());
    Ok(())
}
#[laravel::test(app=create)]
async fn operations(app: Application) -> laravel::Result<()> {
    let f = examples();
    let http = client::fake()
        .with("*/packages/list.json*fields*", f["fields"].clone())
        .with("*/packages/list.json*", f["list"].clone())
        .with("*/explore/popular.json*", f["popular"].clone())
        .with("*/search.json*", f["search"].clone())
        .with("*/packages/psr/log.json", f["details"].clone())
        .with("*/p2/psr/log.json", f["stable"].clone())
        .with("*/p2/psr/log~dev.json", f["dev"].clone())
        .with("*/stats.json", f["stats"].clone())
        .with("*dependents.json?cursor=abc", f["last"].clone())
        .with("*dependents.json*", f["dependents"].clone())
        .with("*changes.json?*", f["changes"].clone())
        .with(
            "*changes.json",
            client::response().status(400).json(&f["initial"]),
        )
        .with("*/statistics.json", f["global"].clone())
        .with("*/api/security-advisories/*", f["security"].clone());
    let c = app.resolve::<Packagist>().await;
    for (v, t) in [(None, None), (Some("psr"), None), (None, Some("library"))] {
        assert_eq!(c.list(v, t, &[]).await?, f["list"]);
    }
    for fields in [
        vec!["type"],
        vec!["repository"],
        vec!["abandoned"],
        vec!["type", "repository", "abandoned"],
    ] {
        assert_eq!(
            c.list(Some("psr"), Some("library"), &fields).await?,
            f["fields"]
        );
    }
    let n = "psr/log";
    assert_eq!(c.popular(2, 5).await?, f["popular"]);
    for (q, tags, kind) in [
        ("monolog", "", ""),
        ("", "psr-3", ""),
        ("log", "", "library"),
    ] {
        assert_eq!(c.search(q, tags, kind, 1, 5).await?, f["search"]);
    }
    for (path, key) in [
        ("/search.json", "search"),
        ("/explore/popular.json", "popular"),
    ] {
        let next = format!("https://packagist.org{path}?page=2&per_page=5");
        assert_eq!(c.next_page(&next, path).await?, f[key]);
    }
    assert_eq!(
        c.search("log", "psr-3", "library", 2, 5).await?,
        f["search"]
    );
    assert_eq!(c.details(n).await?, Some(f["details"].clone()));
    let stable = expand(&c.metadata(n, false, None).await?.body, n)?;
    assert_eq!(stable[1]["license"][0], "MIT");
    assert!(stable[1].get("description").is_none());
    assert!(stable[1]["source"].get("reference").is_none());
    assert_eq!(
        c.metadata(n, true, Some("Thu, 01 Jan 1970 00:00:00 GMT"))
            .await?
            .body,
        f["dev"]
    );
    assert_eq!(c.stats(n).await?, f["stats"]);
    for r in [None, Some("require"), Some("require-dev")] {
        assert_eq!(
            c.dependents(n, r, if r.is_none() { "none" } else { "downloads" })
                .await?,
            f["dependents"]
        );
    }
    assert_eq!(
        c.next_page(
            f["dependents"]["next"].as_str().unwrap(),
            "/packages/psr/log/dependents.json"
        )
        .await?,
        f["last"]
    );
    assert!(
        c.next_page("https://example.org/search.json", "/search.json")
            .await
            .is_err()
    );
    assert_eq!(c.changes(None).await?, f["initial"]);
    assert_eq!(c.changes(Some(16142636710498)).await?, f["changes"]);
    assert_eq!(c.global().await?, f["global"]);
    assert_eq!(
        c.advisories(&[n, "pkg:composer/monolog/monolog"]).await?,
        f["security"]
    );
    assert_eq!(c.updated(123).await?, f["security"]);
    http.assert_sent(|r| {
        r.url()
            .contains("q=log&tags=psr-3&type=library&page=2&per_page=5")
            && r.has_header("authorization", "Bearer test:fake")
    });
    http.assert_not_sent(|r| {
        r.url().contains("repo.packagist.org") && r.has_header("authorization", "Bearer test:fake")
    });
    Ok(())
}
#[laravel::test(app=create)]
async fn gates(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let mut s = app.config().section::<Settings>().clone();
    s.enabled = false;
    assert!(Packagist::new(s.clone())?.global().await.is_err());
    s.enabled = true;
    s.agent = "Datio Worker/1.0 (mailto=YOUR_EMAIL)".into();
    assert!(Packagist::new(s.clone()).is_err());
    s.timeout = 0;
    assert!(s.validate().is_err());
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app=create)]
async fn refresh_queues_missing_details(app: Application) -> laravel::Result<()> {
    db::query!("insert into packagist.sync_state(name,cursor) values('index',1)")
        .statement()
        .await?;
    for name in ["a/one", "b/two", "c/three"] {
        let (vendor, short) = name.split_once('/').unwrap();
        db::query!(
            "insert into packagist.packages(name,vendor,package_name)
             values({name},{vendor},{short})"
        )
        .statement()
        .await?;
    }
    let queue = laravel::queue::fake();
    app.job(QueuePackageRefresh).await.assert_succeeded();
    queue.assert_pushed_times::<FetchPackage>(3);
    queue.assert_pushed::<FetchSecurityAdvisories>();
    Ok(())
}

#[laravel::test(app=create)]
async fn initializing_starts_with_the_index_and_keeps_the_feed_available(
    app: Application,
) -> laravel::Result<()> {
    use datio_sync::{Mode, Phase};
    let queue = laravel::queue::fake();
    assert_eq!(mode().await?, Mode::Initializing);
    assert_eq!(phase().await?, Some(Phase::Index));
    app.job(QueuePackageRefresh).await.assert_succeeded();
    queue.assert_pushed_times::<DiscoverPackages>(1);
    queue.assert_not_pushed::<FetchPackage>();
    queue.assert_not_pushed::<SyncChanges>();

    db::query!("insert into packagist.sync_state(name,cursor) values('index',1)")
        .statement()
        .await?;
    db::query!(
        "insert into packagist.packages(name,vendor,package_name) values('a/one','a','one')"
    )
    .statement()
    .await?;
    assert_eq!(phase().await?, Some(Phase::Details));
    app.job(QueuePackageRefresh).await.assert_succeeded();
    queue.assert_pushed_times::<FetchPackage>(1);
    Ok(())
}

#[test]
fn metadata_without_the_package_entry_yields_no_versions() {
    let listed = serde_json::json!({"packages": {"other/thing": []}});
    assert!(expand(&listed, "psr/log").unwrap().is_empty());
    let malformed = serde_json::json!({"no-packages-key": 1});
    assert!(expand(&malformed, "psr/log").is_err());
}

#[laravel::test(app=create)]
async fn a_package_packagist_stopped_serving_is_marked_deleted_instead_of_failing(
    app: Application,
) -> laravel::Result<()> {
    populate(&app).await?;
    let _http = client::fake().with("*/p2/psr/log.json", client::response().status(404));
    app.job(FetchPackageMetadata {
        name: "psr/log".into(),
        minimum: None,
    })
    .await
    .assert_succeeded();
    let deleted =
        db::query!("select deleted_at is not null from packagist.packages where name='psr/log'")
            .scalar::<bool>()
            .await?;
    assert_eq!(deleted, Some(true));
    Ok(())
}

#[laravel::test(app = create)]
async fn harvests_stored_repository_urls_into_the_order_table(
    app: Application,
) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO packagist.packages (name, vendor, package_name, repository)
         VALUES ('php-fig/log', 'php-fig', 'log', 'https://github.com/php-fig/log')"
    )
    .statement()
    .await?;
    app.job(HarvestRepositories).await.assert_succeeded();
    app.assert_database_has(
        "repositories.orders",
        json!({
            "host": "github.com",
            "path": "php-fig/log",
            "reported_from": "packagist"
        }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn laravel_repositories_are_reported_first_and_checked_daily(
    app: Application,
) -> laravel::Result<()> {
    for name in [
        "a/requires",
        "a/illuminate",
        "a/keyword",
        "a/laravel-name",
        "a/suggests",
        "a/plain",
    ] {
        let repository = format!("https://github.com/{name}");
        db::query!(
            "WITH package AS (
                 INSERT INTO packagist.packages (name, vendor, package_name, repository)
                 VALUES ({name}, 'a', {name}, {repository}) RETURNING id
             )
             INSERT INTO packagist.versions (package_id, version) SELECT id, '1.0.0' FROM package"
        )
        .statement()
        .await?;
    }
    for (name, dependency, kind) in [
        ("a/requires", "laravel/framework", "require-dev"),
        ("a/illuminate", "illuminate/support", "require"),
        ("a/suggests", "laravel/framework", "suggest"),
        ("a/plain", "psr/log", "require"),
    ] {
        db::query!(
            "INSERT INTO packagist.dependencies (version_id, name, requirement, type)
             SELECT v.id, {dependency}, '*', {kind} FROM packagist.versions v
             JOIN packagist.packages p ON p.id = v.package_id WHERE p.name = {name}"
        )
        .statement()
        .await?;
    }
    db::query!(
        "WITH keyword AS (INSERT INTO packagist.keywords (name) VALUES ('Laravel') RETURNING id)
         INSERT INTO packagist.version_keyword (version_id, keyword_id)
         SELECT v.id, keyword.id FROM keyword, packagist.versions v
         JOIN packagist.packages p ON p.id = v.package_id WHERE p.name = 'a/keyword'"
    )
    .statement()
    .await?;

    app.job(HarvestLaravelRepositories).await.assert_succeeded();
    let first = db::query!(
        "SELECT string_agg(path, ',' ORDER BY path) FROM repositories.orders WHERE priority = 1"
    )
    .scalar::<String>()
    .await?;
    assert_eq!(
        first.as_deref(),
        Some("a/illuminate,a/keyword,a/laravel-name,a/requires")
    );
    app.assert_database_count("repositories.orders", 4).await;

    // The next run finds the end of the catalog and rests for a day.
    app.job(HarvestLaravelRepositories).await.assert_succeeded();
    db::query!("UPDATE packagist.packages SET repository = 'https://github.com/a/moved' WHERE name = 'a/requires'")
        .statement()
        .await?;
    app.job(HarvestLaravelRepositories).await.assert_succeeded();
    app.assert_database_count("repositories.orders", 4).await;
    db::query!(
        "UPDATE packagist.sync_state SET updated_at = now() - interval '25 hours'
         WHERE name = 'laravel-repositories'"
    )
    .statement()
    .await?;
    app.job(HarvestLaravelRepositories).await.assert_succeeded();
    app.assert_database_has(
        "repositories.orders",
        json!({"path": "a/moved", "priority": 1}),
    )
    .await;
    Ok(())
}
