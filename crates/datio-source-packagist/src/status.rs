use datio_core::{SourceDriver, sources::*};
use laravel::{config::Config, db, time::Timestamp};

pub fn register(config: &mut Config) {
    let mut definition = SourceDefinition::new(
        "1cef5fba-c265-4bd0-9cda-639f6d8849be",
        "packagist",
        "Packagist",
        "https://packagist.org",
        "Packagist",
    );
    definition.description = Some("Composer package registry metadata".into());
    definition.access = Access {
        endpoints: vec![
            Endpoint {
                kind: "api".into(),
                url: "https://packagist.org".into(),
            },
            Endpoint {
                kind: "metadata".into(),
                url: "https://repo.packagist.org".into(),
            },
        ],
        authentication: vec![
            "identifying-user-agent-with-contact".into(),
            "optional-api-credentials".into(),
        ],
    };
    definition.licenses = vec![License {
        scope: "metadata".into(),
        identifier: None,
        url: None,
    }];
    definition.rate_limits = vec![
        RateLimit {
            key: "api".into(),
            requests: None,
            period_seconds: None,
            concurrency: Some(10),
        },
        RateLimit {
            key: "metadata".into(),
            requests: None,
            period_seconds: None,
            concurrency: Some(20),
        },
    ];
    datio_core::register_source(
        config,
        SourceDriver {
            definition,
            statistics: Statistics::packages("packagist", "Packages"),
            enabled: crate::jobs::enabled,
            collect: || Box::pin(collect()),
        },
    );
}

async fn collect() -> laravel::Result<Observation> {
    let (packages, details): (i64, i64) = db::query!(
        "SELECT count(*),count(details_fetched_at) FROM packagist.packages WHERE deleted_at IS NULL"
    )
    .select_one_as()
    .await?
    .unwrap_or((0, 0));
    let versions = db::query!(
        "SELECT count(*) FROM packagist.versions v JOIN packagist.packages p ON p.id=v.package_id
         WHERE v.deleted_at IS NULL AND p.deleted_at IS NULL"
    )
    .scalar::<i64>()
    .await?;
    let indexed =
        db::query!("SELECT cursor IS NOT NULL FROM packagist.sync_state WHERE name='index'")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
    let changes = db::query!("SELECT updated_at FROM packagist.sync_state WHERE name='changes'")
        .scalar::<Timestamp>()
        .await?;
    let lag = changes.map(|at| (laravel::now().timestamp().as_second() - at.as_second()) / 60);
    let base = datio_sync::Progress {
        index_complete: indexed,
        details_complete: indexed && packages > 0 && details >= packages,
        history_complete: true,
        dump_running: false,
        lag_minutes: lag,
        backlog_after_minutes: 1440,
    };
    let mut observation = Observation::new(datio_sync::derive(base));
    observation.phase = if !indexed {
        Some(Phase::Index)
    } else if details < packages {
        Some(Phase::Details)
    } else {
        None
    };
    observation.last_success_at = changes;
    observation.metrics = vec![
        Metric::records("records_total", Some(packages)),
        Metric::records("versions_total", versions),
        Metric::records("details_complete", Some(details)),
        Metric::records("details_pending", Some(packages - details)),
    ];
    observation.progress.push(Progress::new(
        "initializing",
        Mode::Initializing,
        if base.details_complete {
            ProgressState::Completed
        } else {
            ProgressState::Running
        },
        Unit::Records,
        Some(details),
        indexed.then_some(packages),
    ));
    observation.progress.push(Progress::new(
        "backfilling",
        Mode::Backfilling,
        ProgressState::Completed,
        Unit::Records,
        Some(0),
        Some(0),
    ));
    observation.continuous(Mode::Backlog);
    observation.continuous(Mode::Normal);
    observation.continuous(Mode::Datadump);
    observation.observe_queue("packagist").await?;
    Ok(observation)
}
