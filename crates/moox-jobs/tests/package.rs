use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_jobs::JobsProvider;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/moox_test"),
            ("QUEUE_CONNECTION", "database"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("MOOX_JOBS_TICK_ENABLED", "false"),
        ])
        .with_providers(|providers| {
            providers.add(JobsProvider);
        })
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
        .assert_json_path("failed_jobs", json!([]));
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
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/moox_test"),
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

fn redis_app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/moox_test"),
            ("QUEUE_CONNECTION", "redis"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("REDIS_URL", "redis://127.0.0.1:6379"),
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
