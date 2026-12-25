use std::process::Command;
use std::sync::OnceLock;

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
            providers.add(MooxTestServiceProvider);
        })
        .refresh_database()
}

fn create() -> Application {
    configure().create()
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
            providers.add(TenancyProvider);
            providers.add(MooxTestServiceProvider);
        })
        .refresh_database()
}

fn create_tenancy() -> Application {
    configure_tenancy().create()
}

#[laravel::test(app = create)]
async fn the_status_api_reports_ok(app: Application) {
    app.get("/api/status")
        .await
        .assert_ok()
        .assert_json(json!({ "name": "moox-test", "status": "ok" }));
}

#[laravel::test(app = create)]
async fn the_frontend_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn a_client_route_returns_the_shell(app: Application) {
    app.get("/posts")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn the_posts_api_lists_seeded_posts(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let post = Post::factory().create().await?;
    post.tags().attach(&tag).await?;

    app.get("/api/posts")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.title", post.title.as_str())
        .assert_json_path("data.0.tags.0.name", tag.name.as_str());

    Ok(())
}

#[laravel::test(app = create)]
async fn the_posts_api_shows_a_post_with_tags(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let post = Post::factory().create().await?;
    post.tags().attach(&tag).await?;

    app.get(format!("/api/posts/{}", post.id))
        .await
        .assert_ok()
        .assert_json_path("id", post.id)
        .assert_json_path("tags.0.slug", tag.slug.as_str());

    Ok(())
}

#[laravel::test(app = create)]
async fn a_missing_post_returns_not_found(app: Application) {
    app.get("/api/posts/999999").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn the_tags_api_lists_and_shows_tags(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let tag = Tag::factory().create().await?;
    tag.posts().attach(&post).await?;

    app.get("/api/tags")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.name", tag.name.as_str());

    app.get(format!("/api/tags/{}", tag.id))
        .await
        .assert_ok()
        .assert_json_path("id", tag.id)
        .assert_json_path("posts.0.slug", post.slug.as_str());

    Ok(())
}

#[laravel::test(app = create)]
async fn a_missing_tag_returns_not_found(app: Application) {
    app.get("/api/tags/999999").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn slugs_stay_unique_without_a_tenant_and_repeat_across_tenants(
    app: Application,
) -> laravel::Result<()> {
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
    app.get("https://globex.moox-test.test/api/posts")
        .await
        .assert_ok()
        .assert_json_path("total", 0);
    app.get("https://globex.moox-test.test/api/tags")
        .await
        .assert_ok()
        .assert_json_path("total", 0);
    app.get("https://acme.moox-test.test/api/posts")
        .await
        .assert_ok()
        .assert_json_path("total", 1);
    app.get("https://acme.moox-test.test/api/tags")
        .await
        .assert_ok()
        .assert_json_path("total", 1);
    Ok(())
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
