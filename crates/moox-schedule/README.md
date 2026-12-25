# Moox Schedule

Core crate for scheduled tasks. Every Moox platform includes it by default. The crate also runs on its own, without Moox Core or [`moox-jobs`](../moox-jobs/README.md).

Register `moox_schedule::ScheduleProvider` in the application `app.rs`. The crate ships `moox-schedule:supervise` and the OS-native scheduler units.

## Scope

Moox Schedule manages tasks from the UI and from the database. It is expected to use [Spatie Laravel Schedule Monitor (Rust)](https://spatie.be/docs/laravel-schedule-monitor-rust) for run history.

Laravel still runs the scheduler. Spatie Schedule Monitor records starts, completions, failures and runtimes. It does not start a scheduler or a worker.

## One scheduler per platform

Each Moox platform runs one scheduler. The process count follows the platform. On a tenancy installation, [`moox-tenancy`](../moox-tenancy/README.md) runs tenant work once per tenant through `for_each_tenant`.

## Operating modes

The scheduler trigger is the same Laravel work in every mode. Supervision is a host choice.

| Mode | Who fires the scheduler |
| --- | --- |
| OS-native | `moox-schedule:supervise` writes a launchd agent on macOS or a systemd user unit on Linux. `--load` starts it. The unit keeps `schedule:work` alive with `APP_ENV=production`. The installed platform owns those files |
| Manual | An operator, a container host, a panel, or a third-party supervisor starts `schedule:work` or calls `schedule:run` |
| Shared hosting | A token-protected URL runs `schedule:run`, as Moox PHP did with `/schedule/run` |

`just scheduler` remains the manual local start. It sets `APP_ENV=production` so the scheduler, not local worker ticks, dispatches recurring jobs.

OS-native units also set `APP_ENV=production`. The generated `.env` can stay `local` for Herd. [`moox-jobs`](../moox-jobs/README.md) OS-native worker units use the same environment, so a supervised worker does not dispatch those ticks.

Shared hosting is not implemented yet. [`moox-jobs`](../moox-jobs/README.md) has a separate URL for the queue tick.

`xtask` belongs to the monorepo. A Moox installation does not include `xtask`. OS-native scheduler units for an installed platform cannot depend on `xtask`.

Frontend requests may later invoke due tasks, as WordPress and Moox PHP did. Without traffic, those tasks wait. A dedicated ping URL or host cron remains the reliable trigger.

Windows supervision stays secondary.

## Current

OS-native scheduler units are in place. `moox-schedule:supervise --load` writes and starts the unit. Live Datio keeps the scheduler alive as the launchd agent `com.moox.schedule.datio-worker`. UI- and database-managed tasks, Spatie Schedule Monitor and the shared-hosting URL stay unimplemented. Gaps: [`STATUS.md`](../../STATUS.md).
