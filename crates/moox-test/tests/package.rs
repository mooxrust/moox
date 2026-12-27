use std::cell::RefCell;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_core::CoreProvider;
use moox_tenancy::{TenancyProvider, TenantId, create_tenant, within_tenant};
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
        ])
        .with_providers(|providers| {
            providers.add(moox_api::ApiProvider);
            providers.add(MooxTestServiceProvider);
        })
        .refresh_database()
}

fn create() -> Application {
    boot_app(|| configure().create())
}

fn boot_app(build: impl FnOnce() -> Application) -> Application {
    let guard = app_lock();
    let app = build();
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

fn configure_tenancy() -> ApplicationBuilder {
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
            providers.add(MooxTestServiceProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<moox_tenancy::Users>();
        })
        .refresh_database()
}

fn create_tenancy() -> Application {
    boot_app(|| configure_tenancy().create())
}

#[test]
fn an_app_can_boot_twice_in_one_process() {
    let _guard = app_lock();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(async {
            let first = configure().create();
            first.get("/api/status").await.assert_ok();
            drop(first);
            let second = configure().create();
            second.get("/api/status").await.assert_ok();
        });
}

#[laravel::test(app = create)]
async fn the_status_api_reports_ok(app: Application) {
    let _release = ReleaseApp;
    app.get("/api/status")
        .await
        .assert_ok()
        .assert_json(json!({ "name": "moox-test", "status": "ok" }));
}

#[laravel::test(app = create)]
async fn the_frontend_page_renders(app: Application) {
    let _release = ReleaseApp;
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn a_client_route_returns_the_shell(app: Application) {
    let _release = ReleaseApp;
    app.get("/posts")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn the_old_posts_and_tags_routes_are_gone(app: Application) {
    let _release = ReleaseApp;
    app.get("/api/posts").await.assert_not_found();
    app.get("/api/tags").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn slugs_stay_unique_without_a_tenant_and_repeat_across_tenants(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    let _ = app;
    insert_post("hello", None).await?;
    assert!(insert_post("hello", None).await.is_err());
    insert_post("shared", Some("acme")).await?;
    insert_post("shared", Some("globex")).await?;
    assert!(insert_post("shared", Some("acme")).await.is_err());
    insert_tag("hello", None).await?;
    assert!(insert_tag("hello", None).await.is_err());
    insert_tag("shared", Some("acme")).await?;
    insert_tag("shared", Some("globex")).await?;
    assert!(insert_tag("shared", Some("acme")).await.is_err());
    Ok(())
}

async fn insert_post(slug: &str, tenant_id: Option<&str>) -> laravel::Result<()> {
    laravel::db::table("posts")
        .insert(
            laravel::db::Values::new()
                .set("title", slug)
                .set("slug", slug)
                .set("tenant_id", tenant_id)
                .set("body", slug)
                .set("created_at", laravel::now())
                .set("updated_at", laravel::now()),
        )
        .await?;
    Ok(())
}

#[laravel::test(app = create_tenancy)]
async fn boot_protects_registered_tenant_tables(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    let _ = app;
    for table in ["posts", "tags", "post_tag"] {
        let row = laravel::db::query!(
            "SELECT c.relrowsecurity, c.relforcerowsecurity, EXISTS (SELECT 1 FROM pg_policies WHERE schemaname = 'public' AND tablename = {table} AND policyname = 'moox_tenancy_isolation') AS has_policy FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'public' AND c.relname = {table}"
        )
        .select_one()
        .await?
        .expect("table");
        let enabled: bool = row.try_get("relrowsecurity")?;
        let forced: bool = row.try_get("relforcerowsecurity")?;
        let policy: bool = row.try_get("has_policy")?;
        assert!(enabled && forced && policy);
    }
    Ok(())
}

#[laravel::test(app = create_tenancy)]
async fn attaching_a_tag_writes_the_current_tenant(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    let _ = app;
    create_tenant(
        TenantId::parse("demo").expect("id"),
        "Demo",
        "demo.moox-test.test",
    )
    .await?;
    within_tenant(TenantId::parse("demo").expect("id"), async {
        let tag = Tag::factory().create().await?;
        let post = Post::factory().create().await?;
        post.tags().attach(&tag).await?;
        let post_id = post.id as i64;
        let row = laravel::db::query!("SELECT tenant_id FROM post_tag WHERE post_id = {post_id}")
            .select_one()
            .await?
            .expect("pivot");
        let tenant_id: Option<String> = row.try_get("tenant_id")?;
        assert_eq!(tenant_id.as_deref(), Some("demo"));
        Ok(())
    })
    .await
}

#[laravel::test(app = create_tenancy)]
async fn posts_and_tags_stay_inside_the_current_tenant(app: Application) -> laravel::Result<()> {
    let _release = ReleaseApp;
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    create_tenant(
        TenantId::parse("acme").expect("id"),
        "Acme",
        "acme.moox-test.test",
    )
    .await?;
    create_tenant(
        TenantId::parse("globex").expect("id"),
        "Globex",
        "globex.moox-test.test",
    )
    .await?;
    within_tenant(TenantId::parse("acme").expect("id"), async {
        let tag = Tag::factory().create().await?;
        let post = Post::factory().create().await?;
        post.tags().attach(&tag).await?;
        Ok(())
    })
    .await?;
    within_tenant(TenantId::parse("globex").expect("id"), async {
        let posts = Post::all().await?;
        let tags = Tag::all().await?;
        assert!(posts.is_empty());
        assert!(tags.is_empty());
        Ok(())
    })
    .await?;
    app.scope(async || {
        within_tenant(TenantId::parse("globex").expect("id"), async {
            moox_tenancy::users_create_admin_for_test("globex", "globex-admin@example.test").await
        })
        .await?;
        within_tenant(TenantId::parse("acme").expect("id"), async {
            moox_tenancy::users_create_admin_for_test("acme", "acme-admin@example.test").await
        })
        .await?;
        Ok::<(), laravel::Error>(())
    })
    .await?;
    let globex = login(
        &app,
        "https://globex.moox-test.test",
        "globex-admin@example.test",
    )
    .await;
    let acme = login(
        &app,
        "https://acme.moox-test.test",
        "acme-admin@example.test",
    )
    .await;
    app.get("https://globex.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&globex)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 0);
    app.get("https://globex.moox-test.test/api/admin/v1/test/tags")
        .with_cookies_from(&globex)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 0);
    app.get("https://acme.moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&acme)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1);
    app.get("https://acme.moox-test.test/api/admin/v1/test/tags")
        .with_cookies_from(&acme)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1);
    Ok(())
}

async fn login(app: &Application, host: &str, email: &str) -> laravel::testing::TestResponse {
    app.post(format!("{host}/tenancy/login"))
        .form([("email", email), ("password", "secret-password")])
        .await
}

async fn insert_tag(slug: &str, tenant_id: Option<&str>) -> laravel::Result<()> {
    laravel::db::table("tags")
        .insert(
            laravel::db::Values::new()
                .set("name", slug)
                .set("slug", slug)
                .set("tenant_id", tenant_id)
                .set("created_at", laravel::now())
                .set("updated_at", laravel::now()),
        )
        .await?;
    Ok(())
}
