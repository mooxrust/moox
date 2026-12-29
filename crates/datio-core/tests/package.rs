use datio_core::{DatioCoreProvider, Role, SourceDriver, sources::*};
use laravel::{db, testing::prelude::*, time::ToSpan};
use serde_json::json;

const PLATFORM: &str = "53e4c033-8574-4fdc-b4b2-5277b990c73b";

fn create() -> Application {
    create_with(|| true)
}

fn create_disabled() -> Application {
    create_with(|| false)
}

fn create_with(enabled: fn() -> bool) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/datio_worker"),
            ("CACHE_STORE", "memory"),
            ("DATIO_PLATFORM_ID", PLATFORM),
            ("DATIO_PLATFORM_NAME", "Test Worker"),
            ("DATIO_PLATFORM_ROLES", "worker"),
            ("DATIO_CORE_TOKEN", "test-core-token"),
        ])
        .with_providers(|providers| {
            providers.add(DatioCoreProvider);
        })
        .with_config(datio_core::testing)
        .with_config(move |config, _| {
            let mut definition = SourceDefinition::new(
                "6e51bdc7-eb70-405b-8b5b-574a31dc398b",
                "sample",
                "Sample",
                "https://sample.invalid",
                "Test",
            );
            definition.configuration = json!({"value":10,"run":"first"});
            datio_core::register_source(
                config,
                SourceDriver {
                    definition,
                    // The schema and the label are all a source provides for its statistics.
                    statistics: Statistics::packages("statistics_sample", "Samples"),
                    enabled,
                    collect: || Box::pin(collect()),
                },
            );
        })
        .refresh_database()
        .create()
}

async fn collect() -> laravel::Result<Observation> {
    let value = db::query!("SELECT configuration FROM datio.sources WHERE key='sample'")
        .scalar::<serde_json::Value>()
        .await?
        .unwrap();
    if value["fail"] == true {
        return Err(laravel::Error::msg("fixture collection failure"));
    }
    let done = value["value"].as_i64();
    let mut observation = Observation::new(Mode::Initializing);
    observation.last_success_at = Some(laravel::now().timestamp());
    observation
        .metrics
        .push(Metric::records("records_total", done));
    let mut progress = Progress::new(
        "initializing",
        Mode::Initializing,
        ProgressState::Running,
        Unit::Records,
        done,
        Some(100),
    );
    progress.run_key = value["run"].as_str().map(str::to_owned);
    observation.progress.push(progress);
    observation.continuous(Mode::Normal);
    Ok(observation)
}

#[laravel::test(app=create)]
async fn sources_are_registered_not_hardcoded_and_http_never_collects(
    app: Application,
) -> laravel::Result<()> {
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources", json!([]));
    datio_core::register_sources().await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.source.key", "sample")
        .assert_json_path("sources.0.status.mode", "unknown")
        .assert_json_path("sources.0.metrics", json!([]));
    app.assert_database_count("datio.source_metrics", 0).await;
    app.get("/api/sources/missing").await.assert_not_found();
    Ok(())
}

#[laravel::test(app=create)]
async fn source_snapshots_are_atomic_and_unknown_etas_remain_null(
    app: Application,
) -> laravel::Result<()> {
    datio_core::jobs::refresh_source("sample").await?;
    app.get("/api/sources/sample")
        .await
        .assert_ok()
        .assert_json_path("observations.0.status.platform_id", PLATFORM)
        .assert_json_path("observations.0.status.mode", "initializing")
        .assert_json_path("observations.0.metrics.0.value", 10)
        .assert_json_path("observations.0.progress.0.percent", 10)
        .assert_json_path("observations.0.progress.0.eta_seconds", json!(null))
        .assert_json_path("observations.0.progress.1.percent", json!(null));
    Ok(())
}

#[laravel::test(app=create)]
async fn failed_collection_preserves_last_good_metrics_and_sync_health(
    app: Application,
) -> laravel::Result<()> {
    datio_core::jobs::refresh_source("sample").await?;
    db::query!("UPDATE datio.sources SET configuration=configuration || '{{\"fail\":true}}'::jsonb WHERE key='sample'")
        .statement().await?;
    assert!(datio_core::jobs::refresh_source("sample").await.is_err());
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.metrics.0.value", 10)
        .assert_json_path("sources.0.status.health", "ok")
        .assert_json_path(
            "sources.0.status.collection_error_code",
            "collection_failed",
        )
        .assert_json_path("platform.status", "degraded");
    Ok(())
}

#[laravel::test(app=create)]
async fn source_health_follows_repeated_job_failures_not_single_ones(
    _app: Application,
) -> laravel::Result<()> {
    // The application owns `failed_jobs`, not this crate, so the test provides
    // the shape `observe_queue` reads.
    db::query!(
        "CREATE TABLE failed_jobs (
             id bigint GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY,
             queue varchar(255) NOT NULL,
             failed_at timestamp(6) NOT NULL
         )"
    )
    .statement()
    .await?;
    db::query!(
        "INSERT INTO failed_jobs (queue, failed_at)
         VALUES ('sample', (now() AT TIME ZONE 'UTC') - interval '60 seconds')"
    )
    .statement()
    .await?;

    // One failure is a moment, not a state, and is kept as history only.
    let mut observation = Observation::new(Mode::Normal);
    observation.observe_queue("sample").await?;
    assert_eq!(observation.health, Health::Ok);
    assert_eq!(observation.error_code, None);
    assert!(observation.last_error_at.is_some());

    db::query!(
        "INSERT INTO failed_jobs (queue, failed_at)
         VALUES ('sample', (now() AT TIME ZONE 'UTC') - interval '30 seconds')"
    )
    .statement()
    .await?;

    let mut observation = Observation::new(Mode::Normal);
    observation.observe_queue("sample").await?;
    assert_eq!(observation.health, Health::Degraded);
    assert_eq!(observation.error_code.as_deref(), Some("job_failed"));

    // The source has worked since those failures, so they describe the past.
    let mut observation = Observation::new(Mode::Normal);
    observation.last_success_at = Some(laravel::now().timestamp());
    observation.observe_queue("sample").await?;
    assert_eq!(observation.health, Health::Ok);
    assert_eq!(observation.error_code, None);
    assert!(observation.last_error_at.is_some());

    // Failures spread wider than the window are not a run of failures either.
    db::query!(
        "UPDATE failed_jobs SET failed_at=(now() AT TIME ZONE 'UTC') - interval '20 minutes'
         WHERE failed_at < (now() AT TIME ZONE 'UTC') - interval '45 seconds'"
    )
    .statement()
    .await?;

    let mut observation = Observation::new(Mode::Normal);
    observation.observe_queue("sample").await?;
    assert_eq!(observation.health, Health::Ok);
    assert_eq!(observation.error_code, None);
    Ok(())
}

#[laravel::test(app=create)]
async fn rates_use_observed_work_and_reset_between_runs(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    datio_core::jobs::refresh_source("sample").await?;
    app.travel(10.seconds());
    db::query!("UPDATE datio.sources SET configuration=configuration || '{{\"value\":20}}'::jsonb WHERE key='sample'")
        .statement().await?;
    datio_core::jobs::refresh_source("sample").await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.progress.0.rate_per_second", 1)
        .assert_json_path("sources.0.progress.0.eta_seconds", 80);
    app.travel(10.seconds());
    db::query!("UPDATE datio.sources SET configuration='{{\"value\":5,\"run\":\"second\"}}'::jsonb WHERE key='sample'")
        .statement().await?;
    datio_core::jobs::refresh_source("sample").await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.progress.0.eta_seconds", json!(null));
    Ok(())
}

#[laravel::test(app=create)]
async fn core_ping_is_small_authenticated_and_does_not_collect(app: Application) {
    app.get("/api/datio/core").await.assert_unauthorized();
    app.get("/api/datio/core")
        .header("Authorization", "Bearer wrong")
        .await
        .assert_unauthorized();
    app.get("/api/datio/core")
        .header("Authorization", "Bearer test-core-token")
        .await
        .assert_ok()
        .assert_json_path("id", PLATFORM)
        .assert_json_path("roles", json!(["worker"]))
        .assert_json_path("activity", "idle");
}

#[laravel::test(app=create)]
async fn core_renders_its_temporary_worker_shell(app: Application) {
    app.get("/").await.assert_ok().assert_see("id=\"root\"");
}

#[laravel::test(app=create)]
async fn stale_snapshots_keep_data_but_degrade_platform_health(
    app: Application,
) -> laravel::Result<()> {
    datio_core::jobs::refresh_source("sample").await?;
    app.travel(16.minutes());
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.stale", true)
        .assert_json_path("sources.0.metrics.0.value", 10)
        .assert_json_path("platform.status", "degraded");
    Ok(())
}

#[laravel::test(app=create)]
async fn invalid_observations_do_not_partially_replace_a_snapshot(
    app: Application,
) -> laravel::Result<()> {
    datio_core::jobs::refresh_source("sample").await?;
    db::query!("UPDATE datio.sources SET configuration=configuration || '{{\"value\":200}}'::jsonb WHERE key='sample'")
        .statement().await?;
    assert!(datio_core::jobs::refresh_source("sample").await.is_err());
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.metrics.0.value", 10)
        .assert_json_path("sources.0.progress.0.completed_units", 10)
        .assert_json_path(
            "sources.0.status.collection_error_code",
            "collection_failed",
        );
    Ok(())
}

#[laravel::test(app=create)]
async fn worker_reads_only_its_own_observations(app: Application) -> laravel::Result<()> {
    datio_core::jobs::refresh_source("sample").await?;
    db::query!(
        "INSERT INTO datio.source_statuses (source_id,platform_id,definition_revision,enabled)
         SELECT id,'00000000-0000-4000-8000-000000000001',1,true FROM datio.sources"
    )
    .statement()
    .await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_count_at("sources", 1)
        .assert_json_path("sources.0.status.platform_id", PLATFORM);
    Ok(())
}

#[laravel::test(app=create)]
async fn a_new_definition_revision_is_not_silently_run_by_old_code(
    app: Application,
) -> laravel::Result<()> {
    datio_core::jobs::refresh_source("sample").await?;
    db::query!("UPDATE datio.sources SET revision=2 WHERE key='sample'")
        .statement()
        .await?;
    assert!(datio_core::jobs::refresh_source("sample").await.is_err());
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.source.revision", 2)
        .assert_json_path("sources.0.status.definition_revision", 1)
        .assert_json_path("sources.0.metrics.0.value", 10);
    Ok(())
}

#[laravel::test(app=create)]
async fn collectors_reject_jobs_addressed_to_another_platform(app: Application) {
    app.job(datio_core::jobs::CollectSource {
        key: "sample".into(),
        platform_id: "00000000-0000-4000-8000-000000000001".into(),
    })
    .await
    .assert_failed();
    app.assert_database_count("datio.source_statuses", 0).await;
}

#[laravel::test(app=create)]
async fn catalog_definitions_do_not_require_installed_source_code(
    app: Application,
) -> laravel::Result<()> {
    let definition = SourceDefinition::new(
        "44cb7a61-267b-43f3-862b-70f7cd8b93ac",
        "external",
        "External",
        "https://external.invalid",
        "External",
    );
    datio_core::upsert_definition(&definition).await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_count_at("sources", 1)
        .assert_json_path("sources.0.source.key", "external")
        .assert_json_path("sources.0.status", json!(null))
        .assert_json_path("sources.0.metrics", json!([]));
    assert!(datio_core::jobs::refresh_source("external").await.is_err());
    Ok(())
}

#[laravel::test]
fn source_definitions_reject_plain_credentials_and_invalid_limits() {
    let mut definition = SourceDefinition::new(
        "44cb7a61-267b-43f3-862b-70f7cd8b93ac",
        "external",
        "External",
        "https://external.invalid",
        "External",
    );
    definition.configuration = json!({"auth":{"token":"do-not-store"}});
    assert!(definition.validate().is_err());
    definition.configuration = json!({"credential_ref":"external-access"});
    assert!(definition.validate().is_ok());
    definition.rate_limits.push(RateLimit {
        key: "api".into(),
        requests: Some(1),
        period_seconds: None,
        concurrency: None,
    });
    assert!(definition.validate().is_err());
}

#[laravel::test]
fn identity_rejects_uninstalled_roles() {
    let mut config = laravel::config::Config::default();
    datio_core::register_role(&mut config, Role::Api);
    let settings = datio_core::Settings {
        platform_id: PLATFORM.into(),
        name: "API".into(),
        roles: vec!["worker".into()],
        token: String::new(),
        stale_seconds: 900,
    };
    assert!(settings.validate(&config).is_err());
}

async fn create_sample_schema() -> laravel::Result<()> {
    db::query!(
        "DO $$ BEGIN
             CREATE SCHEMA statistics_sample;
             CREATE TABLE statistics_sample.items (id bigint PRIMARY KEY);
             CREATE TABLE statistics_sample.days (day integer NOT NULL) PARTITION BY RANGE (day);
             CREATE TABLE statistics_sample.days_1 PARTITION OF statistics_sample.days
                 FOR VALUES FROM (0) TO (100);
             CREATE TABLE statistics_sample.days_2 PARTITION OF statistics_sample.days
                 FOR VALUES FROM (100) TO (200);
             INSERT INTO statistics_sample.items SELECT generate_series(1, 50);
             INSERT INTO statistics_sample.days SELECT generate_series(0, 149);
             ANALYZE statistics_sample.items;
             ANALYZE statistics_sample.days;
         END $$"
    )
    .statement()
    .await?;
    Ok(())
}

#[laravel::test(app=create)]
async fn statistics_need_only_the_schema_of_a_source_and_count_partitions_once(
    app: Application,
) -> laravel::Result<()> {
    create_sample_schema().await?;
    datio_core::jobs::refresh_source("sample").await?;
    app.job(datio_core::jobs::CalculateStatistics {
        platform_id: PLATFORM.into(),
    })
    .await
    .assert_succeeded();
    let bytes = db::query!(
        "SELECT pg_total_relation_size('statistics_sample.items')
              + pg_total_relation_size('statistics_sample.days_1')
              + pg_total_relation_size('statistics_sample.days_2')"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    assert!(bytes > 0);
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_count_at("sources.0.statistics", 3)
        .assert_json_path("sources.0.statistics.0.key", "bytes_total")
        .assert_json_path("sources.0.statistics.0.value", bytes)
        .assert_json_path("sources.0.statistics.1.key", "packages_total")
        .assert_json_path("sources.0.statistics.1.label", "Samples")
        .assert_json_path("sources.0.statistics.1.value", 10)
        .assert_json_path("sources.0.statistics.2.key", "rows_total")
        .assert_json_path("sources.0.statistics.2.value", 200)
        .assert_json_path("sources.0.statistics.2.accuracy", "estimated");

    // The five-minute status collection must not remove the hourly values.
    datio_core::jobs::refresh_source("sample").await?;
    app.assert_database_count("datio.source_statistics", 3)
        .await;
    Ok(())
}

#[laravel::test(app=create)]
async fn failed_statistics_keep_the_last_values_and_are_reported(
    app: Application,
) -> laravel::Result<()> {
    create_sample_schema().await?;
    datio_core::jobs::refresh_statistics().await?;
    db::query!("ALTER SCHEMA statistics_sample RENAME TO statistics_gone")
        .statement()
        .await?;
    assert!(datio_core::jobs::refresh_statistics().await.is_err());
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.statistics.2.value", 200)
        .assert_json_path(
            "sources.0.status.statistics_error_message",
            "Statistics could not be calculated; previous values retained",
        );
    db::query!("ALTER SCHEMA statistics_gone RENAME TO statistics_sample")
        .statement()
        .await?;
    datio_core::jobs::refresh_statistics().await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.status.statistics_error_message", json!(null));
    Ok(())
}

#[laravel::test(app=create_disabled)]
async fn a_disabled_source_is_not_measured(app: Application) -> laravel::Result<()> {
    // Its schema does not exist, so measuring it would fail.
    datio_core::jobs::refresh_statistics().await?;
    app.get("/api/sources")
        .await
        .assert_ok()
        .assert_json_path("sources.0.statistics", json!([]))
        .assert_json_path("sources.0.status.statistics_error_message", json!(null));
    Ok(())
}
