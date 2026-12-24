#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Initializing,
    Backfilling,
    Normal,
    Backlog,
    Datadump,
    Paused,
    Disabled,
    Unknown,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Initializing => "initializing",
            Self::Backfilling => "backfilling",
            Self::Normal => "normal",
            Self::Backlog => "backlog",
            Self::Datadump => "datadump",
            Self::Paused => "paused",
            Self::Disabled => "disabled",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Index,
    Details,
    Versions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Index,
    Details,
    Versions,
    Finalize,
    Done,
}

impl Phase {
    pub fn allows(self, stage: Stage) -> bool {
        matches!(
            (self, stage),
            (Self::Index | Self::Finalize, Stage::Index)
                | (Self::Details, Stage::Details)
                | (Self::Versions, Stage::Versions)
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::Details => "details",
            Self::Versions => "versions",
            Self::Finalize => "final index check",
            Self::Done => "done",
        }
    }
}

pub fn allows(phase: Option<Phase>, stage: Stage) -> bool {
    phase.is_none_or(|phase| phase.allows(stage))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub index_complete: bool,
    pub details_complete: bool,
    pub history_complete: bool,
    pub dump_running: bool,
    pub lag_minutes: Option<i64>,
    pub backlog_after_minutes: i64,
}

pub fn derive(progress: Progress) -> Mode {
    if progress.dump_running {
        Mode::Datadump
    } else if !progress.index_complete || !progress.details_complete {
        Mode::Initializing
    } else if progress
        .lag_minutes
        .is_some_and(|lag| lag > progress.backlog_after_minutes)
    {
        Mode::Backlog
    } else if !progress.history_complete {
        Mode::Backfilling
    } else {
        Mode::Normal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_current_phase_is_allowed() {
        assert!(allows(None, Stage::Versions));
        assert!(allows(Some(Phase::Index), Stage::Index));
        assert!(!allows(Some(Phase::Index), Stage::Details));
        assert!(allows(Some(Phase::Finalize), Stage::Index));
        assert!(!allows(Some(Phase::Finalize), Stage::Versions));
        assert!(!allows(Some(Phase::Done), Stage::Index));
    }

    #[test]
    fn modes_are_derived_from_progress() {
        let base = Progress {
            index_complete: true,
            details_complete: true,
            history_complete: true,
            dump_running: false,
            lag_minutes: Some(5),
            backlog_after_minutes: 60,
        };
        assert_eq!(derive(base), Mode::Normal);
        assert_eq!(
            derive(Progress {
                details_complete: false,
                ..base
            }),
            Mode::Initializing
        );
        assert_eq!(
            derive(Progress {
                history_complete: false,
                ..base
            }),
            Mode::Backfilling
        );
        assert_eq!(
            derive(Progress {
                lag_minutes: Some(120),
                ..base
            }),
            Mode::Backlog
        );
        assert_eq!(
            derive(Progress {
                dump_running: true,
                ..base
            }),
            Mode::Datadump
        );
    }
}
