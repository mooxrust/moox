# Moox Schedule

Core crate for scheduled tasks. Every Moox platform includes it by default. The crate also runs on its own, without Moox Core or [`moox-jobs`](../moox-jobs/README.md).

The crate is planned. This README is the contract.

## Scope

Moox Schedule manages tasks from the UI and from the database. It is expected to use [Spatie Laravel Schedule Monitor (Rust)](https://spatie.be/docs/laravel-schedule-monitor-rust) for run history.

Laravel still runs the scheduler. Spatie Schedule Monitor records starts, completions, failures and runtimes. It does not start a scheduler or a worker.

## One scheduler per platform

Each Moox platform runs one scheduler. The process count follows the platform.

## Operating modes

The scheduler trigger is the same Laravel work in every mode. Supervision is a host choice.

| Mode | Who fires the scheduler |
| --- | --- |
| OS-native | launchd or systemd keep `schedule:work` alive, or cron calls `schedule:run` every minute. The installed platform owns the unit files |
| Manual | An operator, a container host, a panel, or a third-party supervisor starts `schedule:work` or calls `schedule:run` |
| Shared hosting | A token-protected URL runs `schedule:run`, as Moox PHP did with `/schedule/run` |

Shared hosting is implemented in this crate: its own enable flag, its own token and its own route. [`moox-jobs`](../moox-jobs/README.md) has a separate URL for the queue tick.

`xtask` belongs to the monorepo. A Moox installation does not include `xtask`. OS-native scheduler units for an installed platform cannot depend on `xtask`.

Frontend requests may later invoke due tasks, as WordPress and Moox PHP did. Without traffic, those tasks wait. A dedicated ping URL or host cron remains the reliable trigger.

Windows supervision stays secondary.

## Current

The crate is not implemented. `datio-worker` still starts `just scheduler` in the foreground. Gaps: [`STATUS.md`](../../STATUS.md).
