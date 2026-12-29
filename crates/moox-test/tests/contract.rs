use std::cell::RefCell;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_core::CoreProvider;
use moox_tenancy::{TenancyProvider, TenantId, create_tenant, within_central, within_tenant};
use moox_test_crate::{MooxTestServiceProvider, Post, Tag};

fn prepare_database() {
    static READY: OnceLock<()> = OnceLock::new();
    READY.get_or_init(|| {
        let role = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "DO $$ BEGIN IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'moox_tenancy') THEN CREATE ROLE moox_tenancy LOGIN PASSWORD 'moox_tenancy' NOSUPERUSER NOBYPASSRLS CREATEDB; END IF; END $$;",
            ])
            .output()
            .expect("role");
        assert!(role.status.success());
        let granted = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/moox_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON DATABASE moox_test TO moox_tenancy; GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
            ])
            .output()
            .expect("grant");
        assert!(granted.status.success());
    });
}

fn configure() -> ApplicationBuilder {
    prepare_database();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            (
                "DATABASE_URL",
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_test",
            ),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_URL", "https://moox-test.test"),
            ("MOOX_TENANCY_MODE", "shared"),
            ("MOOX_TENANCY_CENTRAL_HOST", "moox-test.test"),
            ("MOOX_TENANCY_SUPER_ADMIN_EMAIL", "admin@moox-test.test"),
            ("MOOX_TENANCY_SUPER_ADMIN_PASSWORD", "secret-password"),
        ])
        .with_providers(|providers| {
            providers.add(CoreProvider);
            providers.add(moox_api::ApiProvider);
            providers.add(TenancyProvider);
            providers.add(moox_jobs::JobsProvider);
            providers.add(MooxTestServiceProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<moox_tenancy::Users>();
        })
        .refresh_database()
}

fn create() -> Application {
    let guard = app_lock();
    let app = configure().create();
    HELD.with(|held| *held.borrow_mut() = Some(guard));
    app
}

fn app_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

thread_local! {
    static HELD: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) };
}

struct ReleaseApp;

impl Drop for ReleaseApp {
    fn drop(&mut self) {
        HELD.with(|held| {
            held.borrow_mut().take();
        });
    }
}

async fn install(app: &Application) {
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
}

async fn seed_tenant(id: &str, host: &str) -> laravel::Result<()> {
    create_tenant(TenantId::parse(id)?, id, host).await?;
    Ok(())
}

async fn login(app: &Application, host: &str, email: &str) -> laravel::testing::TestResponse {
    app.post(format!("{host}/tenancy/login"))
        .form([("email", email), ("password", "secret-password")])
        .await
}

#[laravel::test(app = create)]
async fn an_admin_lists_posts_in_the_own_tenant(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    let (post, tag) = within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await?;
        let tag = Tag::factory().create().await?;
        let post = Post::factory().create().await?;
        post.tags().attach(&tag).await?;
        Ok::<_, laravel::Error>((post, tag))
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?include=tags")
        .with_cookies_from(&session)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1)
        .assert_json_path("data.0.title", post.title.as_str())
        .assert_json_path("data.0.tags.0.name", tag.name.as_str())
        .assert_json_missing_path("data.0.tenant_id");
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{}?include=tags",
        post.id
    ))
    .with_cookies_from(&session)
    .await
    .assert_ok()
    .assert_json_path("data.slug", post.slug.as_str())
    .assert_json_path("data.tags.0.slug", tag.slug.as_str());
    Ok(())
}

#[laravel::test(app = create)]
async fn guests_and_plain_users_are_rejected(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_for_test("acme", "user@acme.test").await
    })
    .await?;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .await
        .assert_unauthorized();
    let session = login(&app, "https://acme.moox-test.test", "user@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .await
        .assert_forbidden();
    let guest_write = app
        .post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .json(json!({
            "data": {
                "title": "Hello",
                "slug": "hello-guest",
                "body": "Body"
            }
        }))
        .await;
    assert!(
        guest_write.status() == 401 || guest_write.status() == 403,
        "guest write answered {}",
        guest_write.status()
    );
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": "Hello",
                "slug": "hello-user",
                "body": "Body"
            }
        }))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn hidden_fields_cannot_be_filtered_sorted_or_searched(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?filter[tenant_id]=acme")
        .with_cookies_from(&session)
        .await
        .assert_status(422)
        .assert_json_path("errors.filter[tenant_id].0", "This filter is not allowed.");
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?sort=tenant_id")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?filter[unknown]=1")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?filter[search]=hello")
        .with_cookies_from(&session)
        .await
        .assert_ok();
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?sort=id")
        .with_cookies_from(&session)
        .await
        .assert_ok();
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?per_page=500")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test(app = create)]
async fn records_of_another_tenant_stay_hidden(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    seed_tenant("globex", "globex.moox-test.test").await?;
    let post_id = within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await?;
        Ok::<_, laravel::Error>(Post::factory().create().await?.id)
    })
    .await?;
    within_tenant(TenantId::parse("globex")?, async {
        moox_tenancy::users_create_admin_for_test("globex", "admin@globex.test").await
    })
    .await?;
    let session = login(&app, "https://globex.moox-test.test", "admin@globex.test").await;
    app.get(format!(
        "https://globex.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .await
    .assert_not_found();
    Ok(())
}

#[laravel::test(app = create)]
async fn csrf_protects_state_changing_admin_requests(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_super_admin_impersonating_a_plain_user_is_admitted(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    let user_id = within_tenant(TenantId::parse("acme")?, async {
        Ok::<_, laravel::Error>(
            moox_tenancy::users_create_for_test("acme", "user@acme.test")
                .await?
                .id,
        )
    })
    .await?;
    within_tenant(TenantId::parse("acme")?, async {
        Post::factory().create().await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;
    let central = login(&app, "https://moox-test.test", "admin@moox-test.test").await;
    let started = app
        .post("https://moox-test.test/tenancy/impersonate")
        .with_cookies_from(&central)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    let location = started.header("location").expect("consume url").to_owned();
    let consumed = app.get(&location).await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&consumed)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn expired_impersonation_and_disabled_super_admin_are_rejected(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    let user_id = within_tenant(TenantId::parse("acme")?, async {
        Ok::<_, laravel::Error>(
            moox_tenancy::users_create_for_test("acme", "user@acme.test")
                .await?
                .id,
        )
    })
    .await?;
    let central = login(&app, "https://moox-test.test", "admin@moox-test.test").await;
    let started = app
        .post("https://moox-test.test/tenancy/impersonate")
        .with_cookies_from(&central)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    let location = started.header("location").expect("consume url").to_owned();
    let consumed = app.get(&location).await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&consumed)
        .with_session(json!({
            "moox.impersonating": true,
            "moox.impersonator": 1,
            "moox.impersonation_expires": 1
        }))
        .await
        .assert_unauthorized();

    let started = app
        .post("https://moox-test.test/tenancy/impersonate")
        .with_cookies_from(&central)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    let location = started.header("location").expect("consume url").to_owned();
    let consumed = app.get(&location).await;
    let actor = app
        .scope(async || {
            within_central(async {
                moox_tenancy::find_super_admin_email("admin@moox-test.test").await
            })
            .await
        })
        .await?
        .expect("super admin");
    app.scope(async || moox_tenancy::disable_super_admin(actor.id).await)
        .await?;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&consumed)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn scalar_and_ui_specification_require_an_admin(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await
    })
    .await?;
    app.get("https://acme.moox-test.test/api/admin/v1/docs")
        .await
        .assert_unauthorized();
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/docs")
        .with_cookies_from(&session)
        .await
        .assert_ok()
        .assert_see("Scalar")
        .assert_see_html(r#"src="/api/admin/v1/docs/scalar.js""#)
        .assert_dont_see("jsdelivr");
    app.get("https://acme.moox-test.test/api/admin/v1/docs/scalar.js")
        .await
        .assert_unauthorized();
    app.get("https://acme.moox-test.test/api/admin/v1/docs/scalar.js")
        .with_cookies_from(&session)
        .await
        .assert_ok()
        .assert_header("content-type", "application/javascript; charset=utf-8")
        .assert_see("Scalar");
    let ui = app
        .get("https://acme.moox-test.test/api/admin/v1/ui")
        .with_cookies_from(&session)
        .await;
    ui.assert_ok().assert_json_path("format_version", 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn api_routes_require_login_unless_listed(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    let open = ["/up", "/tenancy/login"];
    let waiting = INITIAL_WAITING;
    let mut paths = Vec::new();
    for route in app.routes().iter() {
        if !route.methods.iter().any(|method| method == "GET") {
            continue;
        }
        if route.uri.contains("{*") && route.uri.starts_with("/api/admin/v1/") {
            paths.extend(admin_get_paths());
            continue;
        }
        if route.uri.contains("fallback") || route.uri.contains('{') {
            continue;
        }
        if route.uri.starts_with("/api") || route.uri == "/up" {
            paths.push(route.uri.clone());
        }
    }
    paths.sort();
    paths.dedup();
    assert!(!paths.is_empty());
    for path in paths {
        if open.iter().any(|item| path == *item) {
            continue;
        }
        if waiting
            .iter()
            .any(|item| path == *item || path.starts_with(&format!("{item}/")))
        {
            continue;
        }
        let response = app.get(format!("https://moox-test.test{path}")).await;
        let status = response.status();
        assert!(
            status == 401 || status == 403,
            "{path} answered {status} without a login"
        );
    }
    assert_waiting_list_only_shrinks(waiting);
    Ok(())
}

const INITIAL_WAITING: &[&str] = &[
    "/api/status",
    "/api/version",
    "/api/tenancy",
    "/api/jobs",
    "/api/jobs/snapshot",
    "/api/jobs/stream",
    "/api/jobs/history",
    "/api/jobs/metrics",
    "/api/jobs/failed",
    "/api/jobs/settings",
];

fn assert_waiting_list_only_shrinks(waiting: &[&str]) {
    for path in waiting {
        assert!(
            INITIAL_WAITING.iter().any(|item| item == path),
            "waiting list grew with {path}"
        );
    }
    let output = std::process::Command::new("git")
        .args(["show", "origin/main:crates/moox-test/tests/contract.rs"])
        .output();
    let Ok(output) = output else {
        return;
    };
    if !output.status.success() {
        return;
    }
    let source = String::from_utf8_lossy(&output.stdout);
    let Some(previous) = waiting_paths(&source) else {
        return;
    };
    for path in waiting {
        assert!(
            previous.iter().any(|item| item == path),
            "waiting list grew with {path}"
        );
    }
}

fn waiting_paths(source: &str) -> Option<Vec<String>> {
    let marker = "const INITIAL_WAITING: &[&str] = &[";
    let start = source.find(marker)?;
    let rest = &source[start + marker.len()..];
    let end = rest.find("];")?;
    Some(
        rest[..end]
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim().trim_end_matches(',');
                trimmed
                    .strip_prefix('"')
                    .and_then(|value| value.strip_suffix('"'))
                    .map(str::to_owned)
            })
            .collect(),
    )
}

fn admin_get_paths() -> Vec<String> {
    let mut paths = vec![
        "/api/admin/v1/openapi.json".into(),
        "/api/admin/v1/ui".into(),
        "/api/admin/v1/ui-schema".into(),
        "/api/admin/v1/docs".into(),
        "/api/admin/v1/docs/scalar.js".into(),
    ];
    let definition = moox_test_crate::definition();
    for resource in &definition.resources {
        let path = moox_api::resource_path(resource.api, definition.area, resource.name);
        paths.push(path.clone());
        paths.push(format!("{path}/1"));
    }
    for endpoint in &definition.endpoints {
        paths.push(endpoint.path.to_owned());
    }
    paths
}

#[laravel::test(app = create)]
async fn query_details_and_hidden_includes_are_enforced(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    let post_id = within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await?;
        let tag = Tag::factory().create().await?;
        let post = Post::factory().create().await?;
        post.tags().attach(&tag).await?;
        Ok::<_, laravel::Error>(post.id)
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?page=abc")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?page=18446744073709551615")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?filter[title][x]=1")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?include=tags.posts")
        .with_cookies_from(&session)
        .await
        .assert_status(422);
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}?filter[title]=News"
    ))
    .with_cookies_from(&session)
    .await
    .assert_status(422)
    .assert_json_path("errors.filter[title].0", "A record accepts include only.");
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}?sort=title"
    ))
    .with_cookies_from(&session)
    .await
    .assert_status(422)
    .assert_json_path("errors.sort.0", "A record accepts include only.");
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}?page=1"
    ))
    .with_cookies_from(&session)
    .await
    .assert_status(422)
    .assert_json_path("errors.page.0", "A record accepts include only.");
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}?per_page=15"
    ))
    .with_cookies_from(&session)
    .await
    .assert_status(422)
    .assert_json_path("errors.per_page.0", "A record accepts include only.");
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}?include=missing"
    ))
    .with_cookies_from(&session)
    .await
    .assert_status(422);
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}?include=tags"
    ))
    .with_cookies_from(&session)
    .await
    .assert_ok()
    .assert_json_missing_path("data.tenant_id")
    .assert_json_missing_path("data.tags.0.tenant_id");
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({ "data": {} }))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test(app = create)]
async fn sessions_cannot_cross_tenant_hosts(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    seed_tenant("globex", "globex.moox-test.test").await?;
    let user_id = within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await?;
        Ok::<_, laravel::Error>(
            moox_tenancy::users_create_for_test("acme", "user@acme.test")
                .await?
                .id,
        )
    })
    .await?;
    within_tenant(TenantId::parse("globex")?, async {
        moox_tenancy::users_create_admin_for_test("globex", "admin@globex.test").await?;
        Post::factory().create().await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;
    let admin = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    let crossed = app
        .get("https://globex.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&admin)
        .await;
    assert!(
        crossed.status() == 401 || crossed.status() == 403,
        "admin session crossed tenant hosts with {}",
        crossed.status()
    );
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&admin)
        .await
        .assert_ok();
    let central = login(&app, "https://moox-test.test", "admin@moox-test.test").await;
    let started = app
        .post("https://moox-test.test/tenancy/impersonate")
        .with_cookies_from(&central)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    let location = started.header("location").expect("consume url").to_owned();
    let consumed = app.get(&location).await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&consumed)
        .await
        .assert_ok();
    let impersonated = app
        .get("https://globex.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&consumed)
        .await;
    assert!(
        impersonated.status() == 401 || impersonated.status() == 403,
        "impersonation session crossed tenant hosts with {}",
        impersonated.status()
    );
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&consumed)
        .await
        .assert_ok();
    let central = login(&app, "https://moox-test.test", "admin@moox-test.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&central)
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test(app = create)]
async fn search_keeps_commas_and_null_published_at_is_returned(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await?;
        let mut post = Post::factory().create().await?;
        post.update()
            .title("hello, world")
            .published_at(None::<laravel::time::Timestamp>)
            .await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts?filter[search]=hello%2C%20world")
        .with_cookies_from(&session)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1)
        .assert_json_path("data.0.title", "hello, world")
        .assert_json_path("data.0.published_at", serde_json::Value::Null);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_central_super_admin_cannot_read_tenant_resources(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    let post_id = within_tenant(TenantId::parse("acme")?, async {
        Ok::<_, laravel::Error>(Post::factory().create().await?.id)
    })
    .await?;
    let session = login(&app, "https://moox-test.test", "admin@moox-test.test").await;
    app.get("https://moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .await
        .assert_forbidden();
    app.get(format!(
        "https://moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .await
    .assert_forbidden();
    app.get("https://moox-test.test/api/admin/v1/docs")
        .with_cookies_from(&session)
        .await
        .assert_ok();
    app.get("https://moox-test.test/api/admin/v1/docs/scalar.js")
        .with_cookies_from(&session)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_session_without_a_bound_host_can_sign_in_again(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .with_session(json!({ "moox.session_host": null }))
        .await
        .assert_unauthorized();
    let again = app
        .post("https://acme.moox-test.test/tenancy/login")
        .with_cookies_from(&session)
        .with_session(json!({ "moox.session_host": null }))
        .form([
            ("email", "admin@acme.test"),
            ("password", "secret-password"),
        ])
        .await;
    again.assert_redirect_to("/tenancy/me");
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&again)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = create)]
async fn an_admin_writes_posts_and_tags_in_the_own_tenant(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    let created = app
        .post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": "Hello",
                "slug": "hello",
                "body": "Body"
            }
        }))
        .await;
    created
        .assert_created()
        .assert_json_path("data.title", "Hello")
        .assert_json_path("data.slug", "hello")
        .assert_json_missing_path("data.tenant_id");
    let post_id = created.json()["data"]["id"].as_u64().expect("post id");
    app.patch(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .json(json!({ "data": { "title": "Updated" } }))
    .await
    .assert_ok()
    .assert_json_path("data.title", "Updated")
    .assert_json_path("data.slug", "hello");
    app.put(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .json(json!({ "data": { "title": "Replaced" } }))
    .await
    .assert_ok()
    .assert_json_path("data.title", "Replaced")
    .assert_json_path("data.slug", "hello");
    let tag = app
        .post("https://acme.moox-test.test/api/admin/v1/test/tags")
        .with_cookies_from(&session)
        .json(json!({ "data": { "name": "News", "slug": "news" } }))
        .await;
    tag.assert_created().assert_json_path("data.name", "News");
    let tag_id = tag.json()["data"]["id"].as_u64().expect("tag id");
    app.delete(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .await
    .assert_no_content();
    app.get(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .await
    .assert_not_found();
    app.delete(format!(
        "https://acme.moox-test.test/api/admin/v1/test/tags/{tag_id}"
    ))
    .with_cookies_from(&session)
    .await
    .assert_no_content();
    Ok(())
}

#[laravel::test(app = create)]
async fn writes_reject_locked_fields_invalid_values_and_other_tenants(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    install(&app).await;
    seed_tenant("acme", "acme.moox-test.test").await?;
    seed_tenant("globex", "globex.moox-test.test").await?;
    let post_id = within_tenant(TenantId::parse("acme")?, async {
        moox_tenancy::users_create_admin_for_test("acme", "admin@acme.test").await?;
        Ok::<_, laravel::Error>(Post::factory().create().await?.id)
    })
    .await?;
    within_tenant(TenantId::parse("globex")?, async {
        moox_tenancy::users_create_admin_for_test("globex", "admin@globex.test").await
    })
    .await?;
    let session = login(&app, "https://acme.moox-test.test", "admin@acme.test").await;
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": "Hello",
                "slug": "hello-lock",
                "body": "Body",
                "tenant_id": "acme"
            }
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.tenant_id.0", "This field is not writable.");
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": "",
                "slug": "hello-empty",
                "body": "Body"
            }
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.title.0", "This field is required.");
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": 12,
                "slug": "hello-type",
                "body": "Body"
            }
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.title.0", "This field must be a string.");
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "title": "Bare",
            "slug": "hello-bare",
            "body": "Body"
        }))
        .await
        .assert_status(422)
        .assert_json_path(
            "errors.data.0",
            "The write body must contain only the data object.",
        );
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": "Hello",
                "slug": "hello-time",
                "body": "Body",
                "published_at": "tomorrow"
            }
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.published_at.0", "This field must be a timestamp.");
    let long_title = "a".repeat(256);
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": long_title,
                "slug": "hello-long",
                "body": "Body"
            }
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.title.0", "This field is too long.");
    app.patch(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .json(json!({ "data": { "created_at": "2026-01-01T00:00:00Z" } }))
    .await
    .assert_status(422)
    .assert_json_path("errors.created_at.0", "This field is not writable.");
    let existing = within_tenant(TenantId::parse("acme")?, async {
        Post::factory().create().await
    })
    .await?;
    app.post("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&session)
        .json(json!({
            "data": {
                "title": "Copy",
                "slug": existing.slug,
                "body": "Body"
            }
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.slug.0", "This slug is already taken.");
    app.patch(format!(
        "https://acme.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&session)
    .json(json!({ "data": { "slug": existing.slug } }))
    .await
    .assert_status(422)
    .assert_json_path("errors.slug.0", "This slug is already taken.");
    let other = login(&app, "https://globex.moox-test.test", "admin@globex.test").await;
    app.patch(format!(
        "https://globex.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&other)
    .json(json!({ "data": { "title": "Stolen" } }))
    .await
    .assert_not_found();
    app.delete(format!(
        "https://globex.moox-test.test/api/admin/v1/test/posts/{post_id}"
    ))
    .with_cookies_from(&other)
    .await
    .assert_not_found();
    Ok(())
}

#[test]
fn a_breaking_openapi_change_is_reported() {
    let previous = serde_json::json!({
        "paths": {
            "/api/admin/v1/test/posts": {
                "get": {
                    "parameters": [
                        { "name": "filter[title]", "in": "query", "schema": { "type": "string" } },
                        { "name": "include", "in": "query", "schema": { "type": "string" } }
                    ],
                    "responses": {
                        "200": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "properties": {
                                            "data": {
                                                "items": {
                                                    "required": ["id", "title"],
                                                    "properties": {
                                                        "id": { "type": "integer" },
                                                        "title": { "type": "string" },
                                                        "tags": {
                                                            "type": "array",
                                                            "items": {
                                                                "type": "object",
                                                                "required": ["name"],
                                                                "properties": {
                                                                    "name": { "type": "string" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    let current = serde_json::json!({
        "paths": {
            "/api/admin/v1/test/posts": {
                "get": {
                    "parameters": [
                        { "name": "include", "in": "query", "required": true, "schema": { "type": "string" } }
                    ],
                    "responses": {
                        "200": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "properties": {
                                            "data": {
                                                "items": {
                                                    "required": ["id"],
                                                    "properties": {
                                                        "id": { "type": "string" },
                                                        "title": { "type": "string" },
                                                        "tags": {
                                                            "type": "array",
                                                            "items": {
                                                                "type": "object",
                                                                "properties": {
                                                                    "slug": { "type": "string" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    let changes = moox_api::breaking_changes(&previous, &current);
    assert!(
        changes
            .iter()
            .any(|change| change.contains("changed type of field id"))
    );
    assert!(
        changes
            .iter()
            .any(|change| change.contains("removed parameter filter[title]"))
    );
    assert!(
        changes
            .iter()
            .any(|change| change.contains("removed field tags.name"))
    );
    assert!(
        changes
            .iter()
            .any(|change| change.contains("added required parameter include"))
    );
    assert!(
        changes
            .iter()
            .any(|change| change.contains("field title") && change.contains("no longer required"))
    );
}

#[test]
fn the_ui_specification_matches_its_schema() {
    let document = moox_api::ui_document(&[moox_test_crate::definition()]);
    let schema = moox_api::ui_schema();
    let compiled = jsonschema::validator_for(&schema).expect("schema");
    assert!(compiled.is_valid(&document));
}
