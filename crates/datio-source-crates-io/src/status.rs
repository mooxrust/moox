use datio_core::{SourceDriver, sources::*};
use laravel::{config::Config, db, time::Timestamp};
use serde_json::json;

pub fn register(config: &mut Config) {
    let mut definition = SourceDefinition::new(
        "377d846b-92c7-4e16-a370-11ba98d2bbec",
        "crates-io",
        "crates.io",
        "https://crates.io",
        "Rust Foundation",
    );
    definition.description = Some("Rust registry metadata, index and download history".into());
    definition.access = Access {
        endpoints: vec![
            Endpoint {
                kind: "api".into(),
                url: "https://crates.io/api/v1".into(),
            },
            Endpoint {
                kind: "dump".into(),
                url: "https://static.crates.io/db-dump.tar.gz".into(),
            },
            Endpoint {
                kind: "sparse-index".into(),
                url: "https://index.crates.io".into(),
            },
            Endpoint {
                kind: "git-index".into(),
                url: "https://github.com/rust-lang/crates.io-index".into(),
            },
            Endpoint {
                kind: "archive".into(),
                url: "https://static.crates.io/archive/version-downloads/".into(),
            },
        ],
        authentication: vec!["identifying-user-agent-with-contact".into()],
    };
    definition.licenses = vec![License {
        scope: "metadata".into(),
        identifier: None,
        url: None,
    }];
    definition.rate_limits = vec![RateLimit {
        key: "api".into(),
        requests: Some(1),
        period_seconds: Some(1),
        concurrency: Some(1),
    }];
    definition.configuration = json!({"history_start":"2014-11-11"});
    datio_core::register_source(
        config,
        SourceDriver {
            definition,
            statistics: Statistics::packages("crates_io", "Crates"),
            enabled: || laravel::config().section::<crate::Settings>().enabled,
            collect: || Box::pin(collect()),
        },
    );
}

async fn collect() -> laravel::Result<Observation> {
    let base = super::progress().await?;
    let mut observation = Observation::new(datio_sync::derive(base));
    observation.phase = if !base.index_complete {
        Some(Phase::Index)
    } else {
        None
    };
    let records = db::query!("SELECT count(*) FROM crates_io.crates WHERE removed_at IS NULL")
        .scalar::<i64>()
        .await?;
    let versions = db::query!("SELECT count(*) FROM crates_io.versions")
        .scalar::<i64>()
        .await?;
    let dependencies = db::query!("SELECT count(*) FROM crates_io.dependencies")
        .scalar::<i64>()
        .await?;
    let (pending, completed): (i64, i64) = db::query!(
        "SELECT count(*) FILTER (WHERE processed_at IS NULL OR processed_at < requested_at),
                count(*) FILTER (WHERE processed_at IS NOT NULL AND processed_at >= requested_at)
         FROM crates_io.pending_crates"
    )
    .select_one_as()
    .await?
    .unwrap_or((0, 0));
    observation.last_success_at = db::query!("SELECT max(finished_at) FROM crates_io.sync_state")
        .scalar::<Option<Timestamp>>()
        .await?
        .flatten();
    observation.metrics = vec![
        Metric::records("records_total", records),
        Metric::records("versions_total", versions),
        Metric::records("dependencies_total", dependencies),
        Metric::records("details_pending", Some(pending)),
    ];
    let snapshot = db::query!("SELECT snapshot_at FROM crates_io.dump_import")
        .scalar::<Timestamp>()
        .await?;
    let mut initialization = Progress::new(
        "initializing",
        Mode::Initializing,
        if snapshot.is_some() {
            ProgressState::Completed
        } else {
            ProgressState::Pending
        },
        Unit::Records,
        snapshot.and(records),
        snapshot.and(records),
    );
    initialization.run_key = snapshot.map(|time| time.to_string());
    observation.progress.push(initialization);
    let history: Option<(i64,i64)> = db::query!(
        "SELECT greatest(0, (d.snapshot_at AT TIME ZONE 'UTC')::date - 91 -
                           greatest(coalesce((s.through_at AT TIME ZONE 'UTC')::date,
                                    (d.snapshot_at AT TIME ZONE 'UTC')::date - 91), DATE '2014-11-11'))::bigint,
                greatest(0, (d.snapshot_at AT TIME ZONE 'UTC')::date - 91 - DATE '2014-11-11')::bigint
         FROM crates_io.dump_import d LEFT JOIN crates_io.sync_state s ON s.name='download-archive'"
    ).select_one_as().await?;
    let (done, total) = history.map_or((None, None), |(done, total)| (Some(done), Some(total)));
    observation.progress.push(Progress::new(
        "backfilling",
        Mode::Backfilling,
        if base.history_complete {
            ProgressState::Completed
        } else {
            ProgressState::Running
        },
        Unit::Days,
        done,
        total,
    ));
    let mut catchup = Progress::new(
        "backlog",
        Mode::Backlog,
        if pending == 0 {
            ProgressState::Completed
        } else {
            ProgressState::Running
        },
        Unit::Records,
        Some(completed),
        Some(completed + pending),
    );
    catchup.run_key = snapshot.map(|time| time.to_string());
    observation.progress.push(catchup);
    observation.continuous(Mode::Normal);
    observation.continuous(Mode::Datadump);
    observation.observe_queue("crates-io").await?;
    if !laravel::config().section::<crate::Settings>().configured() {
        observation.health = Health::Degraded;
        observation.error_code = Some("contact_required".into());
        observation.error_message =
            Some("Configure an identifying User-Agent with contact information".into());
    }
    Ok(observation)
}
