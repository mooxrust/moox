use datio_core::{SourceDriver, sources::*};
use laravel::{config::Config, db};

pub fn register(config: &mut Config) {
    let mut definition = SourceDefinition::new(
        "5b41033d-1caa-4ba5-83f8-c573022f38b9",
        "go",
        "Go modules",
        "https://proxy.golang.org",
        "Google",
    );
    definition.description = Some("Go module index, versions and manifests".into());
    definition.access = Access {
        endpoints: vec![
            Endpoint {
                kind: "index".into(),
                url: "https://index.golang.org/index".into(),
            },
            Endpoint {
                kind: "proxy".into(),
                url: "https://proxy.golang.org/cached-only".into(),
            },
        ],
        authentication: vec![],
    };
    definition.licenses = vec![License {
        scope: "metadata".into(),
        identifier: None,
        url: None,
    }];
    datio_core::register_source(
        config,
        SourceDriver {
            definition,
            statistics: Statistics::packages("go_registry", "Modules"),
            enabled: || laravel::config().section::<crate::Settings>().enabled,
            collect: || Box::pin(collect()),
        },
    );
}

async fn collect() -> laravel::Result<Observation> {
    let catalog = crate::catalog().await?;
    let checked =
        db::query!("SELECT count(*) FROM go_registry.modules WHERE details_checked_at IS NOT NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    let pending = db::query!("SELECT count(*) FROM go_registry.versions WHERE manifest_status='pending' OR info_checked_at IS NULL")
        .scalar::<i64>().await?.unwrap_or(0);
    let finished = (catalog.versions - pending).max(0);
    let base = datio_sync::Progress {
        index_complete: catalog.caught_up || catalog.indexed_through.is_some(),
        details_complete: catalog.finalized_at.is_some(),
        history_complete: pending == 0,
        dump_running: false,
        lag_minutes: catalog
            .last_index_poll_at
            .map(|at| (laravel::now().timestamp().as_second() - at.as_second()) / 60),
        backlog_after_minutes: 60,
    };
    let mut observation = Observation::new(datio_sync::derive(base));
    observation.phase = if !base.index_complete {
        Some(Phase::Index)
    } else if !base.details_complete {
        Some(Phase::Details)
    } else {
        None
    };
    observation.last_success_at = catalog.last_index_poll_at;
    observation.metrics = vec![
        Metric::records("records_total", Some(catalog.modules)),
        Metric::records("versions_total", Some(catalog.versions)),
        Metric::records("details_complete", Some(checked)),
        Metric::records("details_pending", Some((catalog.modules - checked).max(0))),
        Metric::records("manifests_parsed", Some(catalog.parsed_manifests)),
        Metric::records("manifests_unavailable", Some(catalog.unavailable_manifests)),
        Metric::records("manifests_unparsed", Some(catalog.unparsed_manifests)),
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
        Some(checked),
        // Modules found after the initialization are regular work.
        if base.details_complete {
            Some(checked)
        } else {
            catalog.caught_up.then_some(catalog.modules.max(checked))
        },
    ));
    observation.progress.push(Progress::new(
        "backfilling",
        Mode::Backfilling,
        if pending == 0 {
            ProgressState::Completed
        } else {
            ProgressState::Running
        },
        Unit::Records,
        Some(finished),
        Some(catalog.versions.max(finished)),
    ));
    observation.continuous(Mode::Backlog);
    observation.continuous(Mode::Normal);
    observation.continuous(Mode::Datadump);
    observation.observe_queue("go").await?;
    Ok(observation)
}
