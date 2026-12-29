use std::process::Command;
use std::sync::OnceLock;

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_jobs::JobsProvider;

const DATABASE_URL: &str = "postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_test";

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
            ("DATABASE_URL", DATABASE_URL),
            ("QUEUE_CONNECTION", "database"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("MOOX_JOBS_TICK_ENABLED", "false"),
            ("MOOX_JOBS_VERBOSITY", "3"),
            ("MOOX_JOBS_DENSITY", "2"),
            ("REDIS_DB", "15"),
        ])
        .with_providers(|providers| {
            providers.add(JobsProvider);
        })
        // Matches the closed CORS policy that generate writes to every app.
        .with_config(|config, _| config.cors.paths.clear())
        .refresh_database()
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_jobs_api_reports_database_mode(app: Application) {
    app.get("/api/jobs")
        .await
        .assert_ok()
        .assert_json_path("mode", "database")
        .assert_json_path("implemented", true)
        .assert_json_path("connection", "database");
}

#[laravel::test(app = create)]
async fn the_jobs_snapshot_includes_failed_jobs(app: Application) {
    app.get("/api/jobs/snapshot")
        .await
        .assert_ok()
        .assert_json_path("overview.mode", "database")
        .assert_json_path("failed_jobs", json!([]))
        .assert_json_path("profile.verbosity", 3)
        .assert_json_path("profile.density", 2)
        .assert_json_path("profile.capabilities.flow", true)
        .assert_json_path("groups", json!([]));
}

#[laravel::test(app = create)]
async fn history_and_classes_are_available_at_default_verbosity(app: Application) {
    app.get("/api/jobs/history?minutes=60")
        .await
        .assert_ok()
        .assert_json_path("step", 60);
    app.get("/api/jobs/classes").await.assert_ok();
    app.get("/api/jobs/runs").await.assert_ok();
}

#[laravel::test(app = create)]
async fn the_jobs_page_renders(app: Application) {
    app.get("/jobs").await.assert_ok().assert_see("Jobs");
}

#[laravel::test(app = create)]
async fn the_failed_jobs_api_lists_an_empty_set(app: Application) {
    app.get("/api/jobs/failed")
        .await
        .assert_ok()
        .assert_json(json!([]));
}

#[laravel::test(app = create)]
async fn pausing_a_queue_marks_it_paused(app: Application) {
    app.post("/api/jobs/queues/pause")
        .json(json!({ "queue": "default" }))
        .await
        .assert_ok()
        .assert_json_path("queues.0.paused", true);

    app.post("/api/jobs/queues/continue")
        .json(json!({ "queue": "default" }))
        .await
        .assert_ok()
        .assert_json_path("queues.0.paused", false);
}

#[laravel::test(app = create)]
async fn the_queue_tick_is_absent_when_disabled(app: Application) {
    app.get("/queue/work?token=secret").await.assert_not_found();
}

fn tick_app() -> Application {
    prepare_database();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", DATABASE_URL),
            ("QUEUE_CONNECTION", "database"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("MOOX_JOBS_TICK_ENABLED", "true"),
            ("MOOX_JOBS_TICK_TOKEN", "secret"),
        ])
        .with_providers(|providers| {
            providers.add(JobsProvider);
        })
        .refresh_database()
        .create()
}

#[laravel::test(app = tick_app)]
async fn the_queue_tick_rejects_a_wrong_token(app: Application) {
    app.get("/queue/work?token=wrong").await.assert_forbidden();
}

fn essential_app() -> Application {
    prepare_database();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", DATABASE_URL),
            ("QUEUE_CONNECTION", "database"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("MOOX_JOBS_VERBOSITY", "1"),
            ("MOOX_JOBS_DENSITY", "1"),
        ])
        .with_providers(|providers| {
            providers.add(JobsProvider);
        })
        .refresh_database()
        .create()
}

#[laravel::test(app = essential_app)]
async fn essential_verbosity_hides_flow_and_runs(app: Application) {
    app.get("/api/jobs/snapshot")
        .await
        .assert_ok()
        .assert_json_path("profile.verbosity", 1)
        .assert_json_path("profile.capabilities.flow", false)
        .assert_json_path("profile.capabilities.individual_runs", false)
        .assert_json_path("overview.recent", json!([]));
    app.get("/api/jobs/history?minutes=60")
        .await
        .assert_not_found();
    app.get("/api/jobs/runs").await.assert_not_found();
}

fn redis_app() -> Application {
    prepare_database();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", DATABASE_URL),
            ("QUEUE_CONNECTION", "redis"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("REDIS_URL", "redis://127.0.0.1:6379"),
            ("REDIS_DB", "15"),
            ("MOOX_JOBS_VERBOSITY", "3"),
            ("MOOX_JOBS_DENSITY", "2"),
        ])
        .with_providers(|providers| {
            providers.add(JobsProvider);
        })
        .refresh_database()
        .create()
}

#[laravel::test(app = redis_app)]
async fn the_jobs_api_reports_redis_mode(app: Application) {
    app.get("/api/jobs")
        .await
        .assert_ok()
        .assert_json_path("mode", "redis")
        .assert_json_path("implemented", true);
}

#[laravel::test(app = redis_app)]
async fn redis_snapshot_history_and_runs_match_database_mode(app: Application) {
    app.get("/api/jobs/snapshot")
        .await
        .assert_ok()
        .assert_json_path("overview.mode", "redis")
        .assert_json_path("profile.verbosity", 3)
        .assert_json_path("profile.capabilities.history", true)
        .assert_json_path("groups", json!([]));
    app.get("/api/jobs/history?minutes=15")
        .await
        .assert_ok()
        .assert_json_path("step", 60);
    app.get("/api/jobs/runs").await.assert_ok();
    app.get("/api/jobs/classes").await.assert_ok();
}

#[laravel::test(app = create)]
async fn history_rejects_an_unknown_window(app: Application) {
    app.get("/api/jobs/history?minutes=30")
        .await
        .assert_status(422);
}

#[laravel::test(app = create)]
async fn retry_all_on_an_empty_failure_list_is_a_no_op(app: Application) {
    app.post("/api/jobs/failed/retry-all")
        .await
        .assert_ok()
        .assert_json_path("requested", 0)
        .assert_json_path("retried", 0)
        .assert_json_path("failed", 0);
}

#[laravel::test(app = create)]
async fn two_snapshot_readers_share_the_same_sample(app: Application) {
    let first = app.get("/api/jobs/snapshot").await;
    first.assert_ok();
    let second = app.get("/api/jobs/snapshot").await;
    second.assert_ok();
    let left = first.json();
    let right = second.json();
    assert_eq!(left["health"]["sampled_at"], right["health"]["sampled_at"]);
}

fn standard_app() -> Application {
    prepare_database();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", DATABASE_URL),
            ("QUEUE_CONNECTION", "database"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("MOOX_JOBS_VERBOSITY", "2"),
            ("MOOX_JOBS_DENSITY", "3"),
        ])
        .with_providers(|providers| {
            providers.add(JobsProvider);
        })
        .refresh_database()
        .create()
}

#[laravel::test(app = standard_app)]
async fn standard_verbosity_keeps_flow_and_hides_runs(app: Application) {
    app.get("/api/jobs/snapshot")
        .await
        .assert_ok()
        .assert_json_path("profile.verbosity", 2)
        .assert_json_path("profile.density", 3)
        .assert_json_path("profile.capabilities.flow", true)
        .assert_json_path("profile.capabilities.individual_runs", false)
        .assert_json_path("overview.recent", json!([]));
    app.get("/api/jobs/history?minutes=60").await.assert_ok();
    app.get("/api/jobs/runs").await.assert_not_found();
    app.get("/api/jobs/classes").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn restart_signals_workers_and_returns_overview(app: Application) {
    app.post("/api/jobs/restart")
        .await
        .assert_ok()
        .assert_json_path("mode", "database");
}

#[laravel::test(app = create)]
async fn the_profile_api_overrides_env_defaults(app: Application) {
    app.post("/api/jobs/profile")
        .json(json!({ "verbosity": 1, "density": 3 }))
        .await
        .assert_ok()
        .assert_json_path("profile.verbosity", 1)
        .assert_json_path("profile.density", 3)
        .assert_json_path("profile.capabilities.flow", false)
        .assert_json_path("profile.capabilities.individual_runs", false);
    app.get("/api/jobs/snapshot")
        .await
        .assert_ok()
        .assert_json_path("profile.verbosity", 1)
        .assert_json_path("profile.density", 3);
    app.get("/api/jobs/history?minutes=60")
        .await
        .assert_not_found();
    app.get("/api/jobs/runs").await.assert_not_found();
    app.post("/api/jobs/profile")
        .json(json!({ "verbosity": 9, "density": 2 }))
        .await
        .assert_status(422);
}

#[laravel::test(app = create)]
async fn jobs_responses_do_not_allow_any_origin(app: Application) {
    app.get("/api/jobs")
        .header("origin", "https://evil.example")
        .await
        .assert_ok()
        .assert_header_missing("access-control-allow-origin");
    app.request(laravel::http::Method::OPTIONS, "/api/jobs/restart")
        .header("origin", "https://evil.example")
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "content-type")
        .await
        .assert_header_missing("access-control-allow-origin")
        .assert_header_missing("access-control-allow-methods");
}

#[laravel::test(app = create)]
async fn cross_site_jobs_control_posts_are_rejected(app: Application) {
    app.post("/api/jobs/restart")
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden();
    app.post("/api/jobs/queues/pause")
        .header("sec-fetch-site", "cross-site")
        .json(json!({ "queue": "default" }))
        .await
        .assert_forbidden();
}
