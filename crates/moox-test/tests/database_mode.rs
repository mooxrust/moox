use std::cell::RefCell;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_core::CoreProvider;
use moox_tenancy::{TenancyProvider, TenantId, create_tenant, within_tenant};
use moox_test_crate::{MooxTestServiceProvider, Post};

const CENTRAL_URL: &str = "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_test_dbmode";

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
        let exists = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-tAc",
                "SELECT 1 FROM pg_database WHERE datname = 'moox_test_dbmode'",
            ])
            .output()
            .expect("psql");
        if String::from_utf8_lossy(&exists.stdout).trim() != "1" {
            let created = Command::new("psql")
                .args([
                    "postgres://postgres@127.0.0.1/postgres",
                    "-v",
                    "ON_ERROR_STOP=1",
                    "-c",
                    "CREATE DATABASE moox_test_dbmode OWNER moox_tenancy",
                ])
                .status()
                .expect("create database");
            assert!(created.success());
        }
        let granted = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/moox_test_dbmode",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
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
            ("DATABASE_URL", CENTRAL_URL),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_URL", "https://moox-test.test"),
            ("MOOX_TENANCY_MODE", "database"),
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

fn run_suffix() -> String {
    static SUFFIX: OnceLock<String> = OnceLock::new();
    SUFFIX
        .get_or_init(|| std::process::id().to_string())
        .clone()
}

fn tenant_acme() -> String {
    format!("mta{}", run_suffix())
}

fn tenant_globex() -> String {
    format!("mtg{}", run_suffix())
}

fn host_acme() -> String {
    format!("{}.moox-test.test", tenant_acme())
}

fn host_globex() -> String {
    format!("{}.moox-test.test", tenant_globex())
}

fn db_name(id: &str) -> String {
    format!("moox_tenant_{}", id.replace('-', "_"))
}

fn psql(url: &str, sql: &str) -> String {
    let output = Command::new("psql")
        .args([url, "-tAc", sql])
        .output()
        .expect("psql");
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn database_exists(name: &str) -> bool {
    psql(
        "postgres://postgres@127.0.0.1/postgres",
        &format!("SELECT 1 FROM pg_database WHERE datname = '{name}'"),
    ) == "1"
}

fn installation_id() -> String {
    psql(
        CENTRAL_URL,
        "SELECT id FROM moox_tenancy_installation LIMIT 1",
    )
}

fn owned_tenant_database(name: &str, tenant: &str) -> bool {
    if !database_exists(name) {
        return false;
    }
    let has_table = psql(
        &format!("postgres://postgres@127.0.0.1/{name}"),
        "SELECT 1 FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'moox_tenancy_owner'",
    ) == "1";
    if !has_table {
        return false;
    }
    let installation = installation_id();
    if installation.is_empty() {
        return false;
    }
    psql(
        &format!("postgres://postgres@127.0.0.1/{name}"),
        &format!(
            "SELECT tenant_id FROM moox_tenancy_owner WHERE tenant_id = '{tenant}' AND installation_id = '{installation}'"
        ),
    ) == tenant
}

fn drop_foreign_database(name: &str) {
    let terminated = Command::new("psql")
        .args([
            "postgres://postgres@127.0.0.1/postgres",
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            &format!(
                "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{name}' AND pid <> pg_backend_pid();"
            ),
        ])
        .output()
        .expect("terminate foreign connections");
    assert!(terminated.status.success());
    let dropped = Command::new("psql")
        .args([
            "postgres://postgres@127.0.0.1/postgres",
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            &format!("DROP DATABASE IF EXISTS \"{name}\";"),
        ])
        .output()
        .expect("drop foreign database");
    assert!(dropped.status.success());
}

fn drop_owned_tenant_database(name: &str, tenant: &str) {
    if !database_exists(name) {
        return;
    }
    assert!(
        owned_tenant_database(name, tenant),
        "refusing to drop unowned tenant database {name}"
    );
    drop_foreign_database(name);
}

fn drop_run_tenant_databases() {
    let acme = tenant_acme();
    let globex = tenant_globex();
    drop_owned_tenant_database(&db_name(&acme), &acme);
    drop_owned_tenant_database(&db_name(&globex), &globex);
}

fn allocate_tenant(id: &str) {
    let name = db_name(id);
    assert!(
        !database_exists(&name),
        "refusing to replace existing database {name}"
    );
}

async fn prepare_database_mode() {
    laravel::db::migrate().await.expect("migrate");
    laravel::db::query!("TRUNCATE moox_tenancy_impersonation_tokens, moox_tenancy_activity, moox_tenancy_audit, moox_tenancy_domains, moox_tenancy_tenants, moox_tenancy_provisioning, users RESTART IDENTITY CASCADE")
        .statement()
        .await
        .ok();
    drop_run_tenant_databases();
    install_tenancy().await;
}

async fn install_tenancy() {
    let registry = laravel::resolve::<moox_core::InstallerRegistry>()
        .await
        .expect("registry");
    registry
        .run(&["tenancy".to_owned()], &[])
        .await
        .expect("install");
}

async fn seed_tenant(id: &str, host: &str) -> laravel::Result<()> {
    allocate_tenant(id);
    create_tenant(TenantId::parse(id)?, id, host).await?;
    Ok(())
}

async fn login(app: &Application, host: &str, email: &str) -> laravel::testing::TestResponse {
    app.post(format!("{host}/tenancy/login"))
        .form([("email", email), ("password", "secret-password")])
        .await
}

#[laravel::test(app = create)]
async fn database_mode_keeps_admin_posts_in_the_tenant_database(
    app: Application,
) -> laravel::Result<()> {
    let _release = ReleaseApp;
    prepare_database_mode().await;
    let acme = tenant_acme();
    let globex = tenant_globex();
    let acme_host = host_acme();
    let globex_host = host_globex();
    seed_tenant(&acme, &acme_host).await?;
    seed_tenant(&globex, &globex_host).await?;
    let acme_title = within_tenant(TenantId::parse(&acme)?, async {
        moox_tenancy::users_create_admin_for_test(&acme, "admin@acme.test").await?;
        let post = Post::factory().create().await?;
        Ok::<_, laravel::Error>(post.title)
    })
    .await?;
    let (globex_first, globex_second) = within_tenant(TenantId::parse(&globex)?, async {
        moox_tenancy::users_create_admin_for_test(&globex, "admin@globex.test").await?;
        let first = Post::factory().create().await?;
        let second = Post::factory().create().await?;
        Ok::<_, laravel::Error>((first, second))
    })
    .await?;
    app.get(format!("https://{acme_host}/api/admin/v1/test/posts"))
        .await
        .assert_unauthorized();
    let acme_session = login(&app, &format!("https://{acme_host}"), "admin@acme.test").await;
    app.get(format!("https://{acme_host}/api/admin/v1/test/posts"))
        .with_cookies_from(&acme_session)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1)
        .assert_json_path("data.0.title", acme_title.as_str());
    app.get(format!(
        "https://{acme_host}/api/admin/v1/test/posts/{}",
        globex_second.id
    ))
    .with_cookies_from(&acme_session)
    .await
    .assert_not_found();
    app.get(format!(
        "https://{acme_host}/api/admin/v1/test/posts?filter[unknown]=1"
    ))
    .with_cookies_from(&acme_session)
    .await
    .assert_status(422);
    let globex_session = login(&app, &format!("https://{globex_host}"), "admin@globex.test").await;
    app.get(format!("https://{globex_host}/api/admin/v1/test/posts"))
        .with_cookies_from(&globex_session)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 2)
        .assert_see(globex_first.title.as_str())
        .assert_see(globex_second.title.as_str());
    let crossed = app
        .get(format!("https://{globex_host}/api/admin/v1/test/posts"))
        .with_cookies_from(&acme_session)
        .await;
    assert_eq!(crossed.status(), 401);
    app.get(format!("https://{acme_host}/api/admin/v1/test/posts"))
        .with_cookies_from(&acme_session)
        .await
        .assert_ok();
    let central = login(&app, "https://moox-test.test", "admin@moox-test.test").await;
    app.get("https://moox-test.test/api/admin/v1/docs")
        .with_cookies_from(&central)
        .await
        .assert_ok();
    app.get("https://moox-test.test/api/admin/v1/docs/scalar.js")
        .with_cookies_from(&central)
        .await
        .assert_ok();
    app.get("https://moox-test.test/api/admin/v1/test/posts")
        .with_cookies_from(&central)
        .await
        .assert_forbidden();
    drop_run_tenant_databases();
    Ok(())
}
