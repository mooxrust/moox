use std::future::Future;
use std::process::Command;
use std::sync::OnceLock;

use laravel::auth::UserProvider;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::MakesConsoleRequests;
use laravel::testing::prelude::*;
use moox_core::CoreProvider;
use moox_tenancy::{
    State, TenancyProvider, TenantId, Users, cache_key, create_tenant, current, delete_tenant,
    disable_user, for_each_tenant, set_tenant_down, state, within_central, within_tenant,
};
use tokio::sync::{Mutex, MutexGuard};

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
                "SELECT 1 FROM pg_database WHERE datname = 'moox_tenancy_test'",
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
                    "CREATE DATABASE moox_tenancy_test OWNER moox_tenancy",
                ])
                .status()
                .expect("create database");
            assert!(created.success());
        }
        let granted = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/moox_tenancy_test",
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

async fn test_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().await
}

fn configure(mode: &'static str, refresh: bool) -> ApplicationBuilder {
    prepare_database();
    let builder = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            (
                "DATABASE_URL",
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
            ),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_URL", "https://central.tenancy.test"),
            ("MOOX_TENANCY_MODE", mode),
            ("MOOX_TENANCY_CENTRAL_HOST", "central.tenancy.test"),
            ("MOOX_TENANCY_SUPER_ADMIN_EMAIL", "admin@tenancy.test"),
            ("MOOX_TENANCY_SUPER_ADMIN_PASSWORD", "secret-password"),
            ("MOOX_TENANCY_IMPERSONATION_MINUTES", "15"),
        ])
        .with_providers(|providers| {
            providers.add(CoreProvider);
            providers.add(TenancyProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_routing(|routing, _| {
            routing.health("/up");
            routing.web(|route| {
                route.post("/tenancy/fail-after-write", fail_after_write);
            });
        });
    if refresh {
        builder.refresh_database()
    } else {
        builder
    }
}

fn create_shared() -> Application {
    configure("shared", true).create()
}

fn create_database() -> Application {
    configure("database", false).create()
}

async fn fail_after_write() -> laravel::Result<&'static str> {
    let tenant = moox_tenancy::require()?;
    moox_tenancy::users_create_for_test(tenant.as_str(), "rollback@example.test").await?;
    Err(laravel::abort(500))
}

async fn in_tenant<T: Send>(id: &str, work: impl Future<Output = laravel::Result<T>> + Send) -> T {
    within_tenant(TenantId::parse(id).expect("id"), work)
        .await
        .expect("tenant")
}

async fn in_central<T: Send>(work: impl Future<Output = laravel::Result<T>> + Send) -> T {
    within_central(work).await.expect("central")
}

async fn ensure_installed() {
    let registry = laravel::resolve::<moox_core::InstallerRegistry>()
        .await
        .expect("registry");
    registry
        .run(&["tenancy".to_owned()], &[])
        .await
        .expect("install");
}

async fn seed_tenants() {
    ensure_installed().await;
    create_tenant(
        TenantId::parse("acme").expect("id"),
        "Acme",
        "acme.tenancy.test",
    )
    .await
    .expect("acme");
    create_tenant(
        TenantId::parse("globex").expect("id"),
        "Globex",
        "globex.tenancy.test",
    )
    .await
    .expect("globex");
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

fn run_suffix() -> String {
    static SUFFIX: OnceLock<String> = OnceLock::new();
    SUFFIX
        .get_or_init(|| std::process::id().to_string())
        .clone()
}

fn db_acme() -> String {
    format!("a{}", run_suffix())
}

fn db_globex() -> String {
    format!("g{}", run_suffix())
}

fn db_name(id: &str) -> String {
    format!("moox_tenant_{}", id.replace('-', "_"))
}

fn installation_id() -> String {
    psql(
        "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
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
    let acme = db_acme();
    let globex = db_globex();
    drop_owned_tenant_database(&db_name(&acme), &acme);
    drop_owned_tenant_database(&db_name(&globex), &globex);
}

fn allocate_test_database(prefix: &str) -> (String, String) {
    let tenant = format!("{prefix}{}", run_suffix());
    let name = db_name(&tenant);
    assert!(
        !database_exists(&name),
        "refusing to replace existing database {name}"
    );
    (tenant, name)
}

async fn prepare_database_mode() {
    laravel::db::migrate().await.expect("migrate");
    laravel::db::query!("TRUNCATE moox_tenancy_impersonation_tokens, moox_tenancy_activity, moox_tenancy_audit, moox_tenancy_domains, moox_tenancy_tenants, moox_tenancy_provisioning, users RESTART IDENTITY CASCADE")
        .statement()
        .await
        .ok();
    drop_run_tenant_databases();
    ensure_installed().await;
}

async fn seed_database_tenants() {
    let acme = db_acme();
    let globex = db_globex();
    create_tenant(
        TenantId::parse(&acme).expect("id"),
        "Acme",
        "acme.tenancy.test",
    )
    .await
    .expect("acme");
    create_tenant(
        TenantId::parse(&globex).expect("id"),
        "Globex",
        "globex.tenancy.test",
    )
    .await
    .expect("globex");
}

async fn current_database() -> String {
    let row = laravel::db::query!("SELECT current_database() AS name")
        .select_one()
        .await
        .expect("database")
        .expect("row");
    row.try_get("name").expect("name")
}

async fn current_tenant_setting() -> String {
    let row = laravel::db::query!("SELECT current_setting('app.current_tenant', true) AS tenant")
        .select_one()
        .await
        .expect("setting")
        .expect("row");
    row.try_get::<Option<String>>("tenant")
        .expect("tenant")
        .unwrap_or_default()
}

#[laravel::test(app = create_shared)]
async fn unknown_hosts_fail_closed(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || ensure_installed().await).await;
    app.get("https://unknown.tenancy.test/api/tenancy")
        .await
        .assert_not_found();
}

#[laravel::test(app = create_shared)]
async fn health_stays_reachable_without_a_tenant(app: Application) {
    let _guard = test_lock().await;
    app.get("https://unknown.tenancy.test/up").await.assert_ok();
}

#[laravel::test(app = create_shared)]
async fn central_host_has_no_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || ensure_installed().await).await;
    app.get("https://central.tenancy.test/api/tenancy")
        .await
        .assert_ok()
        .assert_json_path("state", "central")
        .assert_json_path("tenant", json!(null));
}

#[laravel::test(app = create_shared)]
async fn tenant_host_resolves_the_mapped_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || seed_tenants().await).await;
    app.get("https://acme.tenancy.test/api/tenancy")
        .await
        .assert_ok()
        .assert_json_path("state", "tenant")
        .assert_json_path("tenant", "acme");
}

#[laravel::test(app = create_shared)]
async fn the_same_email_can_exist_in_two_tenants(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        in_tenant("globex", async {
            moox_tenancy::users_create_for_test("globex", "ada@example.test").await
        })
        .await;
        let duplicate = within_tenant(TenantId::parse("acme").expect("id"), async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        assert!(duplicate.is_err());
    })
    .await;

    app.post("https://acme.tenancy.test/tenancy/users")
        .json(json!({
            "name": "Ada",
            "email": "ada@example.test",
            "password": "secret-password"
        }))
        .await
        .assert_status(404);
}

#[laravel::test(app = create_shared)]
async fn install_creates_the_first_super_admin(app: Application) {
    let _guard = test_lock().await;
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    app.scope(async || {
        in_central(async {
            let admin = Users
                .find_for_login("admin@tenancy.test")
                .await
                .expect("lookup");
            assert!(admin.expect("admin").super_admin);
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn reused_work_does_not_keep_the_previous_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            assert_eq!(moox_tenancy::current().expect("tenant").as_str(), "acme");
            Ok(())
        })
        .await;
        assert!(moox_tenancy::current().is_none());
        in_tenant("globex", async {
            assert_eq!(moox_tenancy::current().expect("tenant").as_str(), "globex");
            Ok(())
        })
        .await;
        assert!(moox_tenancy::current().is_none());
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn nested_tenant_work_restores_the_caller_context(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_central(async {
            in_tenant("acme", async {
                assert_eq!(moox_tenancy::current().expect("tenant").as_str(), "acme");
                assert_eq!(current_tenant_setting().await, "acme");
                Ok(())
            })
            .await;
            assert!(moox_tenancy::current().is_none());
            assert_eq!(moox_tenancy::state(), State::Central);
            assert_eq!(current_tenant_setting().await, "");
            Ok(())
        })
        .await;
        assert_eq!(moox_tenancy::state(), State::Outside);
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn tenants_cannot_read_each_others_users(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        let acme = in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        in_tenant("globex", async {
            moox_tenancy::users_create_for_test("globex", "ada@example.test").await?;
            let seen = Users.find(&acme.id).await?;
            assert!(seen.is_none());
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn jobs_keep_the_dispatching_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::dispatch_touch("acme-job").await
        })
        .await;
        in_tenant("globex", async {
            let rows = laravel::db::query!(
                "SELECT detail FROM moox_tenancy_activity WHERE action = 'job.touch'"
            )
            .select()
            .await?;
            assert!(rows.is_empty());
            Ok(())
        })
        .await;
        in_tenant("acme", async {
            let rows = laravel::db::query!(
                "SELECT detail FROM moox_tenancy_activity WHERE action = 'job.touch'"
            )
            .select()
            .await?;
            assert_eq!(rows.len(), 1);
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn a_worker_job_enters_the_payload_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
    })
    .await;
    app.job(moox_tenancy::TouchTenant {
        tenant_id: TenantId::parse("acme").expect("id"),
        marker: "worker-job".to_owned(),
    })
    .await
    .assert_succeeded();
    app.scope(async || {
        in_tenant("globex", async {
            let rows = laravel::db::query!(
                "SELECT detail FROM moox_tenancy_activity WHERE action = 'job.touch'"
            )
            .select()
            .await?;
            assert!(rows.is_empty());
            Ok(())
        })
        .await;
        in_tenant("acme", async {
            let rows = laravel::db::query!(
                "SELECT detail FROM moox_tenancy_activity WHERE action = 'job.touch'"
            )
            .select()
            .await?;
            assert_eq!(rows.len(), 1);
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn dispatch_without_a_tenant_fails(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        let error = moox_tenancy::dispatch_touch("no-tenant")
            .await
            .expect_err("tenant required");
        assert!(error.to_string().contains("tenant context is required"));
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn impersonation_writes_audit_before_login(app: Application) {
    let _guard = test_lock().await;
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    let user_id = app
        .scope(async || {
            seed_tenants().await;
            in_tenant("acme", async {
                moox_tenancy::users_create_for_test("acme", "ada@example.test").await
            })
            .await
            .id
        })
        .await;

    let login = app
        .post("https://central.tenancy.test/tenancy/login")
        .form([
            ("email", "admin@tenancy.test"),
            ("password", "secret-password"),
        ])
        .await;
    login
        .assert_redirect_to("/tenancy/me")
        .assert_authenticated();

    app.get("https://central.tenancy.test/tenancy/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("user.super_admin", true);

    let started = app
        .post("https://central.tenancy.test/tenancy/impersonate")
        .with_cookies_from(&login)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    started.assert_redirect();
    let location = started.header("location").expect("location").to_owned();

    app.scope(async || {
        in_central(async {
            let audit = laravel::db::query!(
                "SELECT COUNT(*) AS total FROM moox_tenancy_audit WHERE action = 'impersonation.start'"
            )
            .select_one()
            .await?
            .expect("row");
            let total: i64 = audit.try_get("total")?;
            assert!(total >= 1);
            Ok(())
        })
        .await;
        in_tenant("acme", async {
            let activity = laravel::db::query!(
                "SELECT COUNT(*) AS total FROM moox_tenancy_activity WHERE action = 'impersonation.start'"
            )
            .select_one()
            .await?
            .expect("row");
            let total: i64 = activity.try_get("total")?;
            assert!(total >= 1);
            Ok(())
        })
        .await;
    })
    .await;

    let consumed = app.get(&location).await;
    consumed.assert_redirect_to("/tenancy/me");

    let admin_id = app
        .get("https://central.tenancy.test/tenancy/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("user.super_admin", true)
        .assert_json_path("impersonating", false)
        .json()["user"]["id"]
        .as_i64()
        .expect("admin id");

    app.get("https://acme.tenancy.test/tenancy/me")
        .with_cookies_from(&consumed)
        .await
        .assert_ok()
        .assert_json_path("user.email", "ada@example.test")
        .assert_json_path("user.super_admin", false)
        .assert_json_path("impersonating", true)
        .assert_json_path("impersonator", admin_id)
        .assert_json_path("banner", "Impersonation active");

    app.post("https://acme.tenancy.test/tenancy/impersonate/stop")
        .with_cookies_from(&consumed)
        .await
        .assert_redirect_to("https://central.tenancy.test/tenancy/me");

    app.get("https://central.tenancy.test/tenancy/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("user.super_admin", true)
        .assert_json_path("impersonating", false);
}

#[laravel::test(app = create_shared)]
async fn impersonation_can_enter_a_disabled_user(app: Application) {
    let _guard = test_lock().await;
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    let user_id = app
        .scope(async || {
            seed_tenants().await;
            in_tenant("acme", async {
                let user = moox_tenancy::users_create_for_test("acme", "ada@example.test").await?;
                disable_user(user.id).await?;
                Ok(user.id)
            })
            .await
        })
        .await;

    app.post("https://acme.tenancy.test/tenancy/login")
        .form([
            ("email", "ada@example.test"),
            ("password", "secret-password"),
        ])
        .await
        .assert_status(403);

    let login = app
        .post("https://central.tenancy.test/tenancy/login")
        .form([
            ("email", "admin@tenancy.test"),
            ("password", "secret-password"),
        ])
        .await;
    login.assert_authenticated();

    let started = app
        .post("https://central.tenancy.test/tenancy/impersonate")
        .with_cookies_from(&login)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    started.assert_redirect();
    let location = started.header("location").expect("location").to_owned();
    let consumed = app.get(&location).await;
    consumed.assert_redirect_to("/tenancy/me");
    app.get("https://acme.tenancy.test/tenancy/me")
        .with_cookies_from(&consumed)
        .await
        .assert_ok()
        .assert_json_path("user.email", "ada@example.test")
        .assert_json_path("impersonating", true);
}

#[laravel::test(app = create_shared)]
async fn a_disabled_session_is_rejected(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
    })
    .await;

    let login = app
        .post("https://acme.tenancy.test/tenancy/login")
        .form([
            ("email", "ada@example.test"),
            ("password", "secret-password"),
        ])
        .await;
    login.assert_authenticated();

    app.scope(async || {
        in_tenant("acme", async {
            let user = Users
                .find_for_login("ada@example.test")
                .await?
                .expect("user");
            disable_user(user.id).await
        })
        .await;
    })
    .await;

    app.get("https://acme.tenancy.test/tenancy/me")
        .with_cookies_from(&login)
        .await
        .assert_status(401);
}

#[laravel::test(app = create_shared)]
async fn a_tenant_user_cannot_create_another_user(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
    })
    .await;

    let login = app
        .post("https://acme.tenancy.test/tenancy/login")
        .form([
            ("email", "ada@example.test"),
            ("password", "secret-password"),
        ])
        .await;
    login.assert_authenticated();

    app.post("https://acme.tenancy.test/tenancy/users")
        .with_cookies_from(&login)
        .json(json!({
            "name": "Bea",
            "email": "bea@example.test",
            "password": "secret-password"
        }))
        .await
        .assert_status(404);
}

#[laravel::test(app = create_shared)]
async fn a_shared_request_rolls_back_writes_on_server_error(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || seed_tenants().await).await;
    app.post("https://acme.tenancy.test/tenancy/fail-after-write")
        .await
        .assert_status(500);
    app.scope(async || {
        in_tenant("acme", async {
            let seen = Users.find_for_login("rollback@example.test").await?;
            assert!(seen.is_none());
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn a_token_from_another_tenant_host_is_rejected(app: Application) {
    let _guard = test_lock().await;
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    let user_id = app
        .scope(async || {
            seed_tenants().await;
            in_tenant("acme", async {
                moox_tenancy::users_create_for_test("acme", "ada@example.test").await
            })
            .await
            .id
        })
        .await;

    let login = app
        .post("https://central.tenancy.test/tenancy/login")
        .form([
            ("email", "admin@tenancy.test"),
            ("password", "secret-password"),
        ])
        .await;
    login.assert_authenticated();

    let started = app
        .post("https://central.tenancy.test/tenancy/impersonate")
        .with_cookies_from(&login)
        .form([("tenant", "acme"), ("user", &user_id.to_string())])
        .await;
    started.assert_redirect();
    let location = started.header("location").expect("location").to_owned();
    let foreign = location.replace("acme.tenancy.test", "globex.tenancy.test");
    app.get(&foreign).await.assert_status(403);
    app.get(&location).await.assert_redirect_to("/tenancy/me");
}

#[laravel::test(app = create_shared)]
async fn cache_keys_follow_the_current_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        assert_eq!(cache_key("posts"), "outside:posts");
        in_central(async {
            assert_eq!(cache_key("posts"), "central:posts");
            Ok(())
        })
        .await;
        in_tenant("acme", async {
            assert_eq!(cache_key("posts"), "tenant:acme:posts");
            Ok(())
        })
        .await;
        in_tenant("globex", async {
            assert_eq!(cache_key("posts"), "tenant:globex:posts");
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn for_each_tenant_runs_once_per_active_tenant(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        set_tenant_down(&TenantId::parse("globex").expect("id"), true)
            .await
            .expect("down");
        let seen = std::sync::Mutex::new(Vec::new());
        for_each_tenant(|| async {
            seen.lock()
                .expect("lock")
                .push(moox_tenancy::current().expect("tenant").as_str().to_owned());
            Ok(())
        })
        .await
        .expect("each");
        assert_eq!(seen.into_inner().expect("seen"), vec!["acme".to_owned()]);
        assert!(moox_tenancy::current().is_none());
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn deleting_a_tenant_removes_rows_and_queued_jobs(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        in_tenant("globex", async {
            moox_tenancy::users_create_for_test("globex", "ada@example.test").await
        })
        .await;
        ensure_jobs_table().await;
        laravel::db::table("jobs")
            .insert(
                laravel::db::Values::new()
                    .set("queue", "default")
                    .set(
                        "payload",
                        r#"{"data":{"tenant_id":"acme","marker":"keep-out"},"context":{"moox.tenancy.id":"acme"}}"#,
                    )
                    .set("attempts", 0)
                    .set("available_at", laravel::now())
                    .set("created_at", laravel::now()),
            )
            .await
            .expect("acme job");
        laravel::db::table("jobs")
            .insert(
                laravel::db::Values::new()
                    .set("queue", "default")
                    .set(
                        "payload",
                        r#"{"data":{"tenant_id":"globex","marker":"keep"},"context":{"moox.tenancy.id":"globex"}}"#,
                    )
                    .set("attempts", 0)
                    .set("available_at", laravel::now())
                    .set("created_at", laravel::now()),
            )
            .await
            .expect("globex job");
        delete_tenant(&TenantId::parse("acme").expect("id"))
            .await
            .expect("delete");
        assert!(
            moox_tenancy::store_find_for_test("acme")
                .await
                .expect("find")
                .is_none()
        );
        in_tenant("globex", async {
            let users = laravel::db::query!("SELECT email FROM users WHERE email = 'ada@example.test'")
                .select()
                .await?;
            assert_eq!(users.len(), 1);
            Ok(())
        })
        .await;
        let jobs = laravel::db::query!("SELECT payload FROM jobs")
            .select()
            .await
            .expect("jobs");
        assert_eq!(jobs.len(), 1);
        let payload: String = jobs[0].try_get("payload").expect("payload");
        assert!(payload.contains("globex"));
    })
    .await;
    app.get("https://acme.tenancy.test/api/tenancy")
        .await
        .assert_not_found();
    app.get("https://globex.tenancy.test/api/tenancy")
        .await
        .assert_ok()
        .assert_json_path("tenant", "globex");
}

async fn ensure_jobs_table() {
    let connection = laravel::db::default_connection().expect("connection");
    if connection
        .schema()
        .has_table("jobs")
        .await
        .expect("jobs table")
    {
        return;
    }
    connection
        .schema()
        .create("jobs", |table| {
            table.id();
            table.string("queue");
            table.long_text("payload");
            table.integer("attempts").default(0);
            table.timestamp("reserved_at").nullable();
            table.timestamp("available_at");
            table.timestamp("created_at");
        })
        .await
        .expect("create jobs");
}

#[laravel::test(app = create_database)]
async fn database_mode_creates_a_tenant_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        seed_database_tenants().await;
        let acme = db_acme();
        in_tenant(&acme, async {
            assert_eq!(moox_tenancy::current().expect("tenant").as_str(), acme);
            assert_eq!(current_database().await, db_name(&acme));
            Ok(())
        })
        .await;
        in_central(async {
            assert_eq!(current_database().await, "moox_tenancy_test");
            Ok(())
        })
        .await;
    })
    .await;
    app.get("https://acme.tenancy.test/api/tenancy")
        .await
        .assert_ok()
        .assert_json_path("tenant", db_acme());
}

#[laravel::test(app = create_database)]
async fn nested_database_scopes_return_to_the_tenant_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        seed_database_tenants().await;
        let acme = db_acme();
        in_tenant(&acme, async {
            assert_eq!(current_database().await, db_name(&acme));
            in_central(async {
                assert_eq!(current_database().await, "moox_tenancy_test");
                Ok(())
            })
            .await;
            assert_eq!(current_database().await, db_name(&acme));
            Ok(())
        })
        .await;
        delete_tenant(&TenantId::parse(&acme).expect("id"))
            .await
            .expect("delete acme");
        delete_tenant(&TenantId::parse(db_globex()).expect("id"))
            .await
            .expect("delete globex");
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_keeps_two_tenants_apart(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        seed_database_tenants().await;
        let acme = db_acme();
        let globex = db_globex();
        in_tenant(&acme, async {
            moox_tenancy::users_create_for_test(&acme, "ada@acme.test").await
        })
        .await;
        in_tenant(&globex, async {
            moox_tenancy::users_create_for_test(&globex, "bea@globex.test").await?;
            let seen = Users.find_for_login("ada@acme.test").await?;
            assert!(seen.is_none());
            Ok(())
        })
        .await;
    })
    .await;
    app.get("https://globex.tenancy.test/api/tenancy")
        .await
        .assert_ok()
        .assert_json_path("tenant", db_globex());
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_a_foreign_tenant_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("f");
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\""),
            ])
            .status()
            .expect("create foreign database");
        assert!(created.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Keepme",
            "keepme.tenancy.test",
        )
        .await
        .expect_err("foreign database");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert!(
            moox_tenancy::store_find_for_test(&tenant)
                .await
                .expect("find")
                .is_none()
        );
        drop_foreign_database(&name);
    })
    .await;
    app.get("https://keepme.tenancy.test/api/tenancy")
        .await
        .assert_not_found();
}

#[laravel::test(app = create_database)]
async fn database_mode_setup_leaves_an_unowned_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        let (_tenant, name) = allocate_test_database("u");
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\""),
            ])
            .status()
            .expect("create foreign database");
        assert!(created.success());
        prepare_database_mode().await;
        assert!(database_exists(&name));
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn a_down_tenant_stays_unavailable(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        seed_tenants().await;
        set_tenant_down(&TenantId::parse("acme").expect("id"), true)
            .await
            .expect("down");
    })
    .await;
    app.get("https://acme.tenancy.test/api/tenancy")
        .await
        .assert_not_found();
}

fn create_shared_live() -> Application {
    configure("shared", false).create()
}

async fn prepare_shared_live() {
    laravel::db::migrate().await.expect("migrate");
    laravel::db::query!("TRUNCATE moox_tenancy_impersonation_tokens, moox_tenancy_activity, moox_tenancy_audit, moox_tenancy_domains, moox_tenancy_tenants, moox_tenancy_provisioning, users RESTART IDENTITY CASCADE")
        .statement()
        .await
        .ok();
    ensure_installed().await;
}

#[laravel::test(app = create_shared_live)]
async fn shared_mode_isolates_without_a_test_transaction(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_shared_live().await;
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        in_tenant("globex", async {
            let seen = Users.find_for_login("ada@example.test").await?;
            assert!(seen.is_none());
            Ok(())
        })
        .await;
        delete_tenant(&TenantId::parse("acme").expect("id"))
            .await
            .expect("delete");
        create_tenant(
            TenantId::parse("acme").expect("id"),
            "Acme",
            "acme.tenancy.test",
        )
        .await
        .expect("reuse");
        in_tenant("acme", async {
            let leftover = Users.find_for_login("ada@example.test").await?;
            assert!(leftover.is_none());
            Ok(())
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared_live)]
async fn install_protects_an_existing_shared_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_shared_live().await;
    })
    .await;
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "later@example.test").await
        })
        .await;
    })
    .await;
}

#[laravel::test(app = create_shared)]
async fn tenant_administration_requires_login(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || seed_tenants().await).await;
    app.get("https://central.tenancy.test/tenancy/tenants")
        .await
        .assert_status(401);
}

#[laravel::test(app = create_database)]
async fn database_mode_keeps_parallel_requests_apart(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        seed_database_tenants().await;
        let acme = db_acme();
        let globex = db_globex();
        in_tenant(&acme, async {
            moox_tenancy::users_create_for_test(&acme, "ada@acme.test").await
        })
        .await;
        in_tenant(&globex, async {
            moox_tenancy::users_create_for_test(&globex, "bea@globex.test").await
        })
        .await;
    })
    .await;
    let acme_login = app
        .post("https://acme.tenancy.test/tenancy/login")
        .form([("email", "ada@acme.test"), ("password", "secret-password")]);
    let globex_login = app.post("https://globex.tenancy.test/tenancy/login").form([
        ("email", "bea@globex.test"),
        ("password", "secret-password"),
    ]);
    let (acme_login, globex_login) = tokio::join!(acme_login, globex_login);
    acme_login.assert_authenticated();
    globex_login.assert_authenticated();
    let acme = app
        .get("https://acme.tenancy.test/tenancy/me")
        .with_cookies_from(&acme_login);
    let globex = app
        .get("https://globex.tenancy.test/tenancy/me")
        .with_cookies_from(&globex_login);
    let (acme, globex) = tokio::join!(acme, globex);
    acme.assert_ok()
        .assert_json_path("user.email", "ada@acme.test");
    globex
        .assert_ok()
        .assert_json_path("user.email", "bea@globex.test");

    app.post("https://acme.tenancy.test/tenancy/login")
        .form([
            ("email", "bea@globex.test"),
            ("password", "secret-password"),
        ])
        .await
        .assert_redirect()
        .assert_guest();
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_another_installations_tenant_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("o");
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\""),
            ])
            .status()
            .expect("create foreign database");
        assert!(created.success());
        let marked = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "CREATE TABLE moox_tenancy_owner (tenant_id TEXT PRIMARY KEY, installation_id TEXT NOT NULL); INSERT INTO moox_tenancy_owner (tenant_id, installation_id) VALUES ('{tenant}', 'other-installation');"
                ),
            ])
            .status()
            .expect("mark foreign database");
        assert!(marked.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Other",
            "other.tenancy.test",
        )
        .await
        .expect_err("foreign installation");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_preserves_a_preexisting_empty_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("p");
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create empty database");
        assert!(created.success());
        let granted = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
            ])
            .output()
            .expect("grant empty database");
        assert!(granted.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Preserve",
            "preserve.tenancy.test",
        )
        .await
        .expect_err("preexisting empty database");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert!(
            moox_tenancy::store_find_for_test(&tenant)
                .await
                .expect("find")
                .is_none()
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_preserves_objects_in_a_preexisting_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("k");
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create preexisting database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy; CREATE TABLE keep_me (id INTEGER PRIMARY KEY); INSERT INTO keep_me (id) VALUES (1);",
            ])
            .output()
            .expect("prepare preexisting objects");
        assert!(prepared.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Keep",
            "keep.tenancy.test",
        )
        .await
        .expect_err("preexisting objects");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT id FROM keep_me"
            ),
            "1"
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_reclaims_its_own_interrupted_database(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("r");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}')"
                ),
            ])
            .status()
            .expect("record provisioning");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let granted = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
            ])
            .output()
            .expect("grant interrupted database");
        assert!(granted.status.success());
        create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Reclaim",
            "reclaim.tenancy.test",
        )
        .await
        .expect("reclaim");
        assert!(owned_tenant_database(&name, &tenant));
        delete_tenant(&TenantId::parse(&tenant).expect("id"))
            .await
            .expect("delete");
        assert!(!database_exists(&name));
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_hides_a_tenant_after_the_installation_id_changes(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        seed_database_tenants().await;
        let acme = db_acme();
        let original = installation_id();
        laravel::db::query!(
            "UPDATE moox_tenancy_installation SET id = 'other-installation' WHERE id = {original}"
        )
        .statement()
        .await
        .expect("rewrite installation");
        let hidden = within_tenant(TenantId::parse(&acme).expect("id"), async { Ok(()) }).await;
        assert!(hidden.is_err());
        laravel::db::query!(
            "UPDATE moox_tenancy_installation SET id = {original} WHERE id = 'other-installation'"
        )
        .statement()
        .await
        .expect("restore installation");
        delete_tenant(&TenantId::parse(&acme).expect("id"))
            .await
            .expect("delete");
        delete_tenant(&TenantId::parse(db_globex()).expect("id"))
            .await
            .expect("delete globex");
    })
    .await;
}

fn ensure_named_database(name: &str) {
    let exists = psql(
        "postgres://postgres@127.0.0.1/postgres",
        &format!("SELECT 1 FROM pg_database WHERE datname = '{name}'"),
    );
    if exists != "1" {
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create later database");
        assert!(created.success());
    }
    let granted = Command::new("psql")
        .args([
            &format!("postgres://postgres@127.0.0.1/{name}"),
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
        ])
        .output()
        .expect("grant later database");
    assert!(granted.status.success());
}

fn configure_later(mode: &'static str, database: &'static str) -> ApplicationBuilder {
    prepare_database();
    ensure_named_database(database);
    prepare_later_platform(database);
    configure_later_boot(mode, database)
}

fn configure_later_boot(mode: &'static str, database: &'static str) -> ApplicationBuilder {
    prepare_database();
    ensure_named_database(database);
    let url = match database {
        "moox_tenancy_later_shared" => {
            "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_later_shared"
        }
        "moox_tenancy_later_database" => {
            "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_later_database"
        }
        _ => panic!("unknown later database"),
    };
    let mut envs = vec![
        ("DB_CONNECTION", "postgres"),
        ("DATABASE_URL", url),
        ("CACHE_STORE", "memory"),
        ("SESSION_DRIVER", "memory"),
        (
            "APP_KEY",
            "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        ),
        ("APP_URL", "https://central.tenancy.test"),
        ("MOOX_TENANCY_MODE", mode),
        ("MOOX_TENANCY_CENTRAL_HOST", "central.tenancy.test"),
        ("MOOX_TENANCY_SUPER_ADMIN_EMAIL", "admin@tenancy.test"),
        ("MOOX_TENANCY_SUPER_ADMIN_PASSWORD", "secret-password"),
        ("MOOX_TENANCY_IMPERSONATION_MINUTES", "15"),
    ];
    if mode == "database" {
        envs.push(("QUEUE_CONNECTION", "database"));
        envs.push(("DB_QUEUE_CONNECTION", "moox_tenancy_central"));
        envs.push(("DB_QUEUE_FAILED_CONNECTION", "moox_tenancy_central"));
    } else {
        envs.push(("QUEUE_CONNECTION", "sync"));
    }
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(envs)
        .with_providers(|providers| {
            providers.add(CoreProvider);
            providers.add(TenancyProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_routing(|routing, _| {
            routing.health("/up");
        })
}

fn create_later_shared() -> Application {
    configure_later("shared", "moox_tenancy_later_shared").create()
}

fn create_later_database() -> Application {
    configure_later("database", "moox_tenancy_later_database").create()
}

fn restart_later_shared() -> Application {
    configure_later_boot("shared", "moox_tenancy_later_shared").create()
}

fn restart_later_database() -> Application {
    configure_later_boot("database", "moox_tenancy_later_database").create()
}

fn prepare_later_platform(database: &str) {
    let url = format!("postgres://moox_tenancy:moox_tenancy@127.0.0.1/{database}");
    let dropped = Command::new("psql")
        .args([
            &url,
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            "DROP TABLE IF EXISTS moox_tenancy_impersonation_tokens, moox_tenancy_activity, moox_tenancy_audit, moox_tenancy_domains, moox_tenancy_tenants, moox_tenancy_settings, moox_tenancy_provisioning, users, migrations CASCADE",
        ])
        .output()
        .expect("drop later tables");
    assert!(dropped.status.success());
    let created = Command::new("psql")
        .args([
            &url,
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            "CREATE TABLE users (id BIGSERIAL PRIMARY KEY, name VARCHAR(255) NOT NULL, email VARCHAR(255) NOT NULL, email_verified_at TIMESTAMP, password VARCHAR(255) NOT NULL, remember_token VARCHAR(100), created_at TIMESTAMP, updated_at TIMESTAMP, CONSTRAINT users_email_unique UNIQUE (email))",
        ])
        .output()
        .expect("create laravel users");
    assert!(created.status.success());
}

#[laravel::test(app = create_later_shared)]
async fn later_install_shared_isolates_two_tenants(app: Application) {
    let _guard = test_lock().await;
    app.get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_status(503);
    app.get("https://central.tenancy.test/up").await.assert_ok();
    app.command("migrate").await.assert_successful();
    app.get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_status(503);
    let migrated = restart_later_shared();
    migrated
        .get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_status(503);
    migrated
        .get("https://central.tenancy.test/up")
        .await
        .assert_ok();
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    app.get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_ok();
    let installed = restart_later_shared();
    installed
        .get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_ok();
    app.scope(async || {
        seed_tenants().await;
        in_tenant("acme", async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        in_tenant("globex", async {
            let seen = Users.find_for_login("ada@example.test").await?;
            assert!(seen.is_none());
            moox_tenancy::users_create_for_test("globex", "ada@example.test").await?;
            Ok(())
        })
        .await;
        let duplicate = within_tenant(TenantId::parse("acme").expect("id"), async {
            moox_tenancy::users_create_for_test("acme", "ada@example.test").await
        })
        .await;
        assert!(duplicate.is_err());
        in_tenant("globex", async {
            let seen = Users.find_for_login("ada@example.test").await?;
            assert_eq!(seen.expect("globex user").email, "ada@example.test");
            Ok(())
        })
        .await;
    })
    .await;
    app.get("https://acme.tenancy.test/api/tenancy")
        .await
        .assert_ok()
        .assert_json_path("tenant", "acme");
}

#[laravel::test(app = create_later_database)]
async fn later_install_database_isolates_two_tenants(app: Application) {
    let _guard = test_lock().await;
    app.get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_status(503);
    app.get("https://central.tenancy.test/up").await.assert_ok();
    app.command("migrate").await.assert_successful();
    app.get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_status(503);
    let migrated = restart_later_database();
    migrated
        .get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_status(503);
    migrated
        .get("https://central.tenancy.test/up")
        .await
        .assert_ok();
    app.command("moox:install --only=tenancy")
        .await
        .assert_successful();
    app.get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_ok();
    let installed = restart_later_database();
    installed
        .get("https://central.tenancy.test/tenancy/login")
        .await
        .assert_ok();
    app.scope(async || {
        seed_database_tenants().await;
        let acme = db_acme();
        let globex = db_globex();
        in_tenant(&acme, async {
            moox_tenancy::users_create_for_test(&acme, "ada@acme.test").await
        })
        .await;
        in_tenant(&globex, async {
            let seen = Users.find_for_login("ada@acme.test").await?;
            assert!(seen.is_none());
            moox_tenancy::users_create_for_test(&globex, "ada@acme.test").await?;
            Ok(())
        })
        .await;
        let duplicate = within_tenant(TenantId::parse(&acme).expect("id"), async {
            moox_tenancy::users_create_for_test(&acme, "ada@acme.test").await
        })
        .await;
        assert!(duplicate.is_err());
        delete_tenant(&TenantId::parse(&acme).expect("id"))
            .await
            .expect("delete acme");
        delete_tenant(&TenantId::parse(&globex).expect("id"))
            .await
            .expect("delete globex");
    })
    .await;
    app.get("https://acme.tenancy.test/api/tenancy")
        .await
        .assert_not_found();
}

#[laravel::test(app = create_database)]
async fn database_mode_preserves_an_owned_database_when_migration_fails(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("m");
        let installation = installation_id();
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create owned database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy; SET ROLE moox_tenancy; CREATE TABLE moox_tenancy_owner (tenant_id TEXT PRIMARY KEY, installation_id TEXT NOT NULL); INSERT INTO moox_tenancy_owner (tenant_id, installation_id) VALUES ('{tenant}', '{installation}'); CREATE TABLE keep_me (id INTEGER PRIMARY KEY); INSERT INTO keep_me (id) VALUES (1); CREATE TABLE moox_tenancy_tenants (id INTEGER PRIMARY KEY);"
                ),
            ])
            .output()
            .expect("prepare owned database");
        assert!(prepared.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Migrate",
            "migrate.tenancy.test",
        )
        .await
        .expect_err("migration failure");
        assert!(error.to_string().contains("migration") || error.to_string().contains("already exists"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT id FROM keep_me"
            ),
            "1"
        );
        assert!(owned_tenant_database(&name, &tenant));
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_interrupted_provision_when_objects_exist(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("i");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}')"
                ),
            ])
            .status()
            .expect("record provisioning");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "CREATE TABLE keep_me (id INTEGER PRIMARY KEY); INSERT INTO keep_me (id) VALUES (1);",
            ])
            .output()
            .expect("prepare objects");
        assert!(prepared.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Interrupted",
            "interrupted.tenancy.test",
        )
        .await
        .expect_err("objects");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT id FROM keep_me"
            ),
            "1"
        );
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT 1 FROM pg_catalog.pg_tables WHERE schemaname = 'public' AND tablename = 'moox_tenancy_owner'"
            ),
            ""
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_interrupted_provision_when_a_custom_schema_exists(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("s");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}')"
                ),
            ])
            .status()
            .expect("record provisioning");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://moox_tenancy:moox_tenancy@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "CREATE SCHEMA legacy; CREATE TABLE legacy.keep_me (id INTEGER PRIMARY KEY); INSERT INTO legacy.keep_me (id) VALUES (1);",
            ])
            .output()
            .expect("prepare custom schema");
        assert!(prepared.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Schema",
            "schema.tenancy.test",
        )
        .await
        .expect_err("custom schema");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT id FROM legacy.keep_me"
            ),
            "1"
        );
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT 1 FROM pg_catalog.pg_tables WHERE schemaname = 'public' AND tablename = 'moox_tenancy_owner'"
            ),
            ""
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_interrupted_provision_when_a_view_or_sequence_exists(
    app: Application,
) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("v");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}')"
                ),
            ])
            .status()
            .expect("record provisioning");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://moox_tenancy:moox_tenancy@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "CREATE SEQUENCE keep_seq; CREATE VIEW keep_view AS SELECT 1 AS id;",
            ])
            .output()
            .expect("prepare view and sequence");
        assert!(prepared.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "View",
            "view.tenancy.test",
        )
        .await
        .expect_err("view or sequence");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT 1 FROM pg_catalog.pg_class c JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'public' AND c.relname = 'keep_view'"
            ),
            "1"
        );
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT 1 FROM pg_catalog.pg_tables WHERE schemaname = 'public' AND tablename = 'moox_tenancy_owner'"
            ),
            ""
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_resumes_an_incomplete_provision_after_a_crash(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("c");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_tenants (id, name, down) VALUES ('{tenant}', 'Crash', true); INSERT INTO moox_tenancy_domains (host, tenant_id) VALUES ('crash.tenancy.test', '{tenant}'); INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}');"
                ),
            ])
            .status()
            .expect("record crash state");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let granted = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
            ])
            .output()
            .expect("grant interrupted database");
        assert!(granted.status.success());
        create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Crash",
            "crash.tenancy.test",
        )
        .await
        .expect("resume");
        assert!(owned_tenant_database(&name, &tenant));
        delete_tenant(&TenantId::parse(&tenant).expect("id"))
            .await
            .expect("delete");
        assert!(!database_exists(&name));
        create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Crash",
            "crash.tenancy.test",
        )
        .await
        .expect("recreate");
        delete_tenant(&TenantId::parse(&tenant).expect("id"))
            .await
            .expect("delete again");
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_deletes_an_incomplete_empty_provision_after_a_crash(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("d");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_tenants (id, name, down) VALUES ('{tenant}', 'Crash', true); INSERT INTO moox_tenancy_domains (host, tenant_id) VALUES ('crash-delete.tenancy.test', '{tenant}'); INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}');"
                ),
            ])
            .status()
            .expect("record crash state");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let granted = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "GRANT ALL ON SCHEMA public TO moox_tenancy; ALTER SCHEMA public OWNER TO moox_tenancy;",
            ])
            .output()
            .expect("grant interrupted database");
        assert!(granted.status.success());
        delete_tenant(&TenantId::parse(&tenant).expect("id"))
            .await
            .expect("delete incomplete");
        assert!(!database_exists(&name));
        assert!(
            moox_tenancy::store_find_for_test(&tenant)
                .await
                .expect("find")
                .is_none()
        );
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_keeps_the_caller_context_when_tenant_entry_fails(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let caller = format!("x{}", run_suffix());
        let target = format!("y{}", run_suffix());
        let caller_db = db_name(&caller);
        let target_db = db_name(&target);
        assert!(!database_exists(&caller_db));
        assert!(!database_exists(&target_db));
        create_tenant(
            TenantId::parse(&caller).expect("id"),
            "Caller",
            "caller.tenancy.test",
        )
        .await
        .expect("caller");
        create_tenant(
            TenantId::parse(&target).expect("id"),
            "Target",
            "target.tenancy.test",
        )
        .await
        .expect("target");
        let marked = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{target_db}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "UPDATE moox_tenancy_owner SET installation_id = 'other-installation' WHERE tenant_id = '{target}'"
                ),
            ])
            .status()
            .expect("mismatch owner");
        assert!(marked.success());
        within_tenant(TenantId::parse(&caller).expect("id"), async {
            let failed = within_tenant(TenantId::parse(&target).expect("id"), async { Ok(()) }).await;
            assert!(failed.is_err());
            assert_eq!(state(), State::Tenant);
            assert_eq!(current().expect("caller").as_str(), caller);
            assert_eq!(cache_key("posts"), format!("tenant:{caller}:posts"));
            assert_eq!(current_database().await, caller_db);
            Ok(())
        })
        .await
        .expect("caller context");
        within_central(async {
            let failed = within_tenant(TenantId::parse(&target).expect("id"), async { Ok(()) }).await;
            assert!(failed.is_err());
            assert_eq!(state(), State::Central);
            assert!(current().is_none());
            assert_eq!(cache_key("posts"), "central:posts");
            Ok(())
        })
        .await
        .expect("central context");
        let restored = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{target_db}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "UPDATE moox_tenancy_owner SET installation_id = '{}' WHERE tenant_id = '{target}'",
                    installation_id()
                ),
            ])
            .status()
            .expect("restore owner");
        assert!(restored.success());
        delete_tenant(&TenantId::parse(&caller).expect("id"))
            .await
            .expect("delete caller");
        delete_tenant(&TenantId::parse(&target).expect("id"))
            .await
            .expect("delete target");
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_setup_leaves_a_preexisting_foreign_sentinel(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        let (_tenant, name) = allocate_test_database("z");
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\""),
            ])
            .status()
            .expect("create foreign database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "CREATE TABLE keep_me (id INTEGER PRIMARY KEY); INSERT INTO keep_me (id) VALUES (1);",
            ])
            .output()
            .expect("prepare sentinel");
        assert!(prepared.status.success());
        prepare_database_mode().await;
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT id FROM keep_me"
            ),
            "1"
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_interrupted_provision_when_a_large_object_exists(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("l");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}')"
                ),
            ])
            .status()
            .expect("record provisioning");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://moox_tenancy:moox_tenancy@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "SELECT lo_from_bytea(0, 'keep-me');",
            ])
            .output()
            .expect("prepare large object");
        assert!(prepared.status.success());
        let error = create_tenant(
            TenantId::parse(&tenant).expect("id"),
            "Large",
            "large.tenancy.test",
        )
        .await
        .expect_err("large object");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT encode(lo_get(oid), 'escape') FROM pg_largeobject_metadata"
            ),
            "keep-me"
        );
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT 1 FROM pg_catalog.pg_tables WHERE schemaname = 'public' AND tablename = 'moox_tenancy_owner'"
            ),
            ""
        );
        drop_foreign_database(&name);
    })
    .await;
}

#[laravel::test(app = create_database)]
async fn database_mode_refuses_incomplete_delete_when_a_large_object_exists(app: Application) {
    let _guard = test_lock().await;
    app.scope(async || {
        prepare_database_mode().await;
        let (tenant, name) = allocate_test_database("q");
        let installation = installation_id();
        let recorded = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "INSERT INTO moox_tenancy_tenants (id, name, down) VALUES ('{tenant}', 'Large', true); INSERT INTO moox_tenancy_domains (host, tenant_id) VALUES ('large-delete.tenancy.test', '{tenant}'); INSERT INTO moox_tenancy_provisioning (tenant_id, installation_id) VALUES ('{tenant}', '{installation}');"
                ),
            ])
            .status()
            .expect("record crash state");
        assert!(recorded.success());
        let created = Command::new("psql")
            .args([
                "postgres://postgres@127.0.0.1/postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!("CREATE DATABASE \"{name}\" OWNER moox_tenancy"),
            ])
            .status()
            .expect("create interrupted database");
        assert!(created.success());
        let prepared = Command::new("psql")
            .args([
                &format!("postgres://moox_tenancy:moox_tenancy@127.0.0.1/{name}"),
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                "SELECT lo_from_bytea(0, 'keep-me');",
            ])
            .output()
            .expect("prepare large object");
        assert!(prepared.status.success());
        let error = delete_tenant(&TenantId::parse(&tenant).expect("id"))
            .await
            .expect_err("large object");
        assert!(error.to_string().contains("not owned by this installation"));
        assert!(database_exists(&name));
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT encode(lo_get(oid), 'escape') FROM pg_largeobject_metadata"
            ),
            "keep-me"
        );
        assert_eq!(
            psql(
                &format!("postgres://postgres@127.0.0.1/{name}"),
                "SELECT 1 FROM pg_catalog.pg_tables WHERE schemaname = 'public' AND tablename = 'moox_tenancy_owner'"
            ),
            ""
        );
        assert!(
            moox_tenancy::store_find_for_test(&tenant)
                .await
                .expect("find")
                .is_some()
        );
        drop_foreign_database(&name);
        let cleaned = Command::new("psql")
            .args([
                "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_tenancy_test",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "DELETE FROM moox_tenancy_domains WHERE tenant_id = '{tenant}'; DELETE FROM moox_tenancy_tenants WHERE id = '{tenant}'; DELETE FROM moox_tenancy_provisioning WHERE tenant_id = '{tenant}';"
                ),
            ])
            .status()
            .expect("clean leftover tenant rows");
        assert!(cleaned.success());
    })
    .await;
}
