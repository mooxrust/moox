use datio_core::{SourceDriver, sources::*};
use laravel::{config::Config, db};

pub fn register(config: &mut Config) {
    let mut definition = SourceDefinition::new(
        "d51d3853-c1c0-4847-a287-dc1ab382687c",
        "repositories",
        "Repositories",
        "https://datio.one",
        "Datio",
    );
    definition.description = Some("Shared repository fetch orders".into());
    definition.licenses = vec![License {
        scope: "orders".into(),
        identifier: None,
        url: None,
    }];
    datio_core::register_source(
        config,
        SourceDriver {
            definition,
            statistics: Statistics::repositories("repositories"),
            enabled: || laravel::config().section::<crate::Settings>().enabled,
            collect: || Box::pin(collect()),
        },
    );
}

async fn collect() -> laravel::Result<Observation> {
    let total = db::query!("SELECT count(*) FROM repositories.orders")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let pending = db::query!("SELECT count(*) FROM repositories.orders WHERE fetched_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let fetched = total - pending;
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
        Metric::records("records_total", Some(total)),
        Metric::records("details_complete", Some(fetched)),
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
        Some(fetched),
        Some(total),
    ));
    observation.continuous(Mode::Normal);
    Ok(observation)
}
