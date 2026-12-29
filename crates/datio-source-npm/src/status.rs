use datio_core::{SourceDriver, sources::*};
use laravel::config::Config;

pub fn register(config: &mut Config) {
    let mut definition = SourceDefinition::new(
        "5c28b7db-2908-4ed8-b447-399f02039109",
        "npm",
        "npm",
        "https://www.npmjs.com",
        "npm / GitHub",
    );
    definition.description = Some("JavaScript registry metadata and downloads".into());
    definition.access = Access {
        endpoints: vec![
            Endpoint {
                kind: "registry".into(),
                url: "https://registry.npmjs.org".into(),
            },
            Endpoint {
                kind: "changes".into(),
                url: "https://replicate.npmjs.com".into(),
            },
            Endpoint {
                kind: "downloads".into(),
                url: "https://api.npmjs.org".into(),
            },
        ],
        authentication: vec![],
    };
    definition.licenses = vec![License {
        scope: "metadata".into(),
        identifier: None,
        url: None,
    }];
    definition.configuration = serde_json::json!({"history_start":"2015-01-10"});
    datio_core::register_source(
        config,
        SourceDriver {
            definition,
            statistics: Statistics::packages("npm_registry", "Packages"),
            enabled: || laravel::config().section::<crate::Settings>().enabled,
            collect: || Box::pin(collect()),
        },
    );
}

async fn collect() -> laravel::Result<Observation> {
    let catalog = crate::catalog().await?;
    let base = super::progress().await?;
    let mut observation = Observation::new(datio_sync::derive(base));
    observation.phase = if !base.index_complete {
        Some(Phase::Index)
    } else if !base.details_complete {
        Some(Phase::Details)
    } else {
        None
    };
    observation.last_success_at = catalog.last_poll_at;
    observation.metrics = vec![
        Metric::records("records_total", Some(catalog.packages)),
        Metric::records("versions_total", Some(catalog.versions)),
        Metric::records("details_complete", Some(catalog.enriched)),
        Metric::records(
            "details_pending",
            Some((catalog.packages - catalog.enriched).max(0)),
        ),
        Metric::records("downloads_tracked", Some(catalog.downloads_tracked)),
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
        Some(catalog.enriched),
        // Packages found after the initialization are regular work.
        if base.details_complete {
            Some(catalog.enriched)
        } else {
            catalog.caught_up.then_some(catalog.packages)
        },
    ));
    observation.progress.push(Progress::new(
        "backfilling",
        Mode::Backfilling,
        ProgressState::Unknown,
        Unit::Days,
        None,
        None,
    ));
    observation.continuous(Mode::Backlog);
    observation.continuous(Mode::Normal);
    observation.continuous(Mode::Datadump);
    observation.observe_queue("npm").await?;
    Ok(observation)
}
