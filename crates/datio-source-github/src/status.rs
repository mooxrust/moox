use datio_core::{SourceDriver, sources::*};
use laravel::{config::Config, db};

pub fn register(config: &mut Config) {
    let mut definition = SourceDefinition::new(
        "ceff559c-38dc-4dbb-beec-47c7719921de",
        "github",
        "GitHub",
        "https://github.com",
        "GitHub",
    );
    definition.description = Some("GitHub repository metadata for known orders".into());
    definition.access = Access {
        endpoints: vec![Endpoint {
            kind: "api".into(),
            url: "https://api.github.com".into(),
        }],
        authentication: vec!["optional-token".into()],
    };
    definition.licenses = vec![License {
        scope: "metadata".into(),
        identifier: None,
        url: Some(
            "https://docs.github.com/en/site-policy/github-terms/github-terms-of-service".into(),
        ),
    }];
    definition.rate_limits = vec![RateLimit {
        key: "rest".into(),
        requests: Some(5000),
        period_seconds: Some(3600),
        concurrency: None,
    }];
    datio_core::register_source(
        config,
        SourceDriver {
            definition,
            statistics: Statistics::repositories("github"),
            enabled: crate::jobs::enabled,
            collect: || Box::pin(collect()),
        },
    );
}

async fn collect() -> laravel::Result<Observation> {
    let pending = db::query!(
        "SELECT count(*) FROM repositories.orders WHERE host = 'github.com' AND fetched_at IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let stored = db::query!("SELECT count(*) FROM github.repositories")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let total = pending + stored;
    let base = datio_sync::Progress {
        index_complete: true,
        details_complete: pending == 0,
        history_complete: true,
        dump_running: false,
        lag_minutes: None,
        backlog_after_minutes: 1440,
    };
    let mut observation = Observation::new(datio_sync::derive(base));
    observation.metrics = vec![
        Metric::records("records_total", Some(stored)),
        Metric::records("details_complete", Some(stored)),
        Metric::records("details_pending", Some(pending)),
    ];
    observation.progress.push(Progress::new(
        "initializing",
        Mode::Initializing,
        if pending == 0 {
            ProgressState::Completed
        } else {
            ProgressState::Running
        },
        Unit::Records,
        Some(stored),
        Some(total),
    ));
    observation.continuous(Mode::Normal);
    observation.observe_queue("github").await?;
    Ok(observation)
}
