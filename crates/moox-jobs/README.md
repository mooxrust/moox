# Moox Jobs

Core crate for queues, workers, jobs, status and control. Every Moox platform includes it by default. The crate also runs on its own, without Moox Core or [`moox-schedule`](../moox-schedule/README.md).

Register `moox_jobs::JobsProvider` in the application `app.rs`. The crate ships status migrations, REST, the shared-hosting tick, the worker commands and the standalone Jobs UI at `/jobs`.

## Scope

On a tenancy installation, [`moox-tenancy`](../moox-tenancy/README.md) binds queued work to the tenant in the job payload. Jobs carry `tenant_id` and attach `moox_tenancy::bind_tenant`. Without that crate, jobs run as today.

Moox Jobs owns the complete job implementation:

- queue drivers, worker process, job dispatch and execution
- status of workers, queues and jobs
- control: pause, continue, retry, restart, failed jobs

[`laravel-queue-dashboard`](https://github.com/MeysamRezazadeh/laravel-queue-dashboard), [`laravel-horizon`](https://github.com/rivervo/laravel-horizon) and [`rupirate-horizon`](https://crates.io/crates/rupirate-horizon) are templates for that control surface.

Laravel still executes `queue:work`. Moox Jobs owns how a platform starts, observes and controls that work.

## Queue driver modes

Moox Jobs has four operating modes. Each one is a queue backend. Status, pending jobs, control and the worker path follow that backend. Status lives in the same technology as the queue.

| Mode | Driver | Jobs live in | Status lives in | Worker | Current |
| --- | --- | --- | --- | --- | --- |
| Database | `database` | `jobs` table | the same database | local `queue:work` | implemented |
| Redis | `redis` | Redis or Valkey | Redis or Valkey | local `queue:work` | implemented |
| SQS | `sqs` | Amazon SQS | SQS, plus `failed_jobs` unless failed jobs are discarded | local `queue:work` | not yet |
| Cloud | `cloud` | Laravel Cloud managed queues | Laravel Cloud | Cloud scales the workers | not yet |

Database and Redis are implemented. SQS and Cloud stay named here and in the [`STATUS.md`](../../STATUS.md) backlog.

Laravel also has `sync` and `discard`. `sync` runs a job in the current process and is the test default. `discard` drops dispatched jobs. Those two connections are not Moox Jobs operating modes.

Current platforms set `QUEUE_CONNECTION=database`. Redis URLs in the blueprints do not select the Redis queue driver.

Laravel creates `jobs`, `failed_jobs` and the batch tables. Moox Jobs creates `moox_jobs_workers`, `moox_jobs_runs`, `moox_jobs_minutes`, `moox_jobs_snapshots`, `moox_jobs_counters`, `moox_jobs_health` and `moox_jobs_profile` for database mode, and Redis keys `moox:jobs:workers`, `moox:jobs:runs:{connection}:{queue}`, `moox:jobs:minutes:{connection}`, `moox:jobs:snapshot:{connection}`, `moox:jobs:counters:{connection}`, `moox:jobs:health:{connection}` and `moox:jobs:profile:{connection}` for Redis mode.

### SQS and Cloud

Cloud managed queues are backed by SQS. Both drivers use the Laravel `sqs` feature, FIFO queues and payload overflow. The operating differences are:

| | SQS | Cloud |
| --- | --- | --- |
| Queues | the host creates SQS queues and sets IAM and queue URLs | Cloud provisions the queues |
| Failed jobs | `failed_jobs` in the app database, unless discarded | Laravel Cloud dashboard |
| Worker | the platform runs `queue:work` | Cloud starts, scales and rolls workers |
| Status and control | Moox Jobs reads SQS and the app | Cloud dashboard already shows depth, throughput and failed jobs |

## Workers

Moox currently starts one queue worker per platform when the driver needs a worker. Jobs itself does not require that topology. Every `queue:work` process records its own runs, heartbeats and minute events. Incoming, backlog and the shared snapshot stay with the server sampler, so extra workers add counts instead of overwriting them.

`moox-jobs:work` starts a supervised worker. It reads `MOOX_JOBS_QUEUES` and `MOOX_JOBS_CONCURRENCY`, then runs `queue:work`. A restart signal makes `queue:work` exit cleanly; `moox-jobs:work` starts it again. Stop signals end both processes. An empty queue list uses the connection default queue.

A further worker process is valid whenever a platform needs isolation, a second queue set, or more throughput.

`cloud` is the exception: Laravel Cloud runs and scales the workers.

Local Herd development starts the same command through the generated `dev:queue` script after `just generate <app>`. If the OS-native worker unit for that app is installed, Generate writes a Herd `dev` script without `dev:queue`, so the dashboard host does not start a second worker.

## Supervision modes

Supervision is independent of the queue driver. The worker command stays the same.

| Mode | Who keeps the worker running |
| --- | --- |
| OS-native | `moox-jobs:supervise` writes a launchd agent on macOS or a systemd user unit on Linux. `--load` starts it. The unit sets `APP_ENV=production`. The installed platform owns those files |
| Manual | An operator, a container host, a panel, or a third-party supervisor that restarts `moox-jobs:work`, including by webhook |
| Shared hosting | A token-protected `GET /queue/work` runs one queue tick with `queue:work --max-jobs=1 --stop-when-empty` |

Shared hosting is implemented in this crate: `MOOX_JOBS_TICK_ENABLED`, `MOOX_JOBS_TICK_TOKEN` and `/queue/work?token=`. [`moox-schedule`](../moox-schedule/README.md) has a separate URL for the scheduler.

UI and API control pause, continue, retry, restart and failed jobs. They do not fork a long-running worker. CLI, OS or the tick URL execute the work.

`xtask` belongs to the monorepo. A Moox installation does not include `xtask`. OS-native worker units for an installed platform cannot depend on `xtask`.

Herd serves the local web app. Herd idle-stop is not a worker operating mode.

Windows supervision stays secondary.

## Profiles

Two environment values select the default collection and presentation. Both accept only `1`, `2` or `3`. There is no automatic switch, and load never changes the layout. The Jobs UI can override both values on the queue backend. Density changes only the layout. A verbosity change needs confirmation because workers then collect a different set of metrics, and jobs processed at the new level do not get the skipped detail later.

| Value | `MOOX_JOBS_VERBOSITY` | `MOOX_JOBS_DENSITY` |
| --- | --- | --- |
| 1 | Essential: workers, queue state, open failures, control | Individual: runs and failures first |
| 2 | Standard: flow, averages, history, failure groups | Balanced: compact KPIs, trends, last runs |
| 3 | Detailed: individual runs, classes, percentiles, slow jobs, failure details | Throughput: flow and health, queue drain, classes, groups, drilldown |

Disabled collection skips buffering and writes. Capabilities in the snapshot hide cards and REST endpoints that the current verbosity does not collect. `MOOX_JOBS_KEEP_HOURS` keeps individual runs for at most 24 hours and 1,000 rows per queue. Minute aggregates stay for seven days.

## Incoming, history and snapshot

Laravel 0.5 has no global dispatch event. Incoming is measured only when a source reports a confirmed dispatch total through `observe_confirmed_dispatch_total`. That total is stored on the queue backend, so a CLI or server dispatch still reaches the sampler. Otherwise the sampler estimates incoming from stock change, including delayed and reserved jobs, plus final departures recorded by every worker. Retries count as attempts, not departures. The snapshot names the source as `measured`, `estimated` or `unknown`.

One server sampler refreshes the shared snapshot from persisted minutes, runs and queue depth. REST, SSE and the polling fallback read that prepared stand. Extra dashboard viewers do not query queue sizes again. If no worker has flushed recently, the server still updates queue depth and marks the snapshot stale.

Oldest pending is the age of the next available job. It is not a measured wait time. Drain time is shown only when net drain is positive.

## REST

| Method | Path | Does |
| --- | --- | --- |
| `GET` | `/api/jobs` | Mode, queue depth, oldest pending, workers, recent runs, failed count |
| `GET` | `/api/jobs/snapshot` | Overview, profile, health, failed jobs and groups |
| `GET` | `/api/jobs/stream` | SSE snapshot every two seconds |
| `GET` | `/api/jobs/history?minutes=` | Minute history for 15, 60, 360, 1440 or 10080 |
| `GET` | `/api/jobs/classes` | Job classes, averages and p95 for the last hour |
| `GET` | `/api/jobs/runs` | Paginated runs, optional `job_id`, `queue` and `slow` |
| `GET` | `/api/jobs/failed` | Failed jobs, optional `group` and `job_id` |
| `GET` | `/api/jobs/failed/{id}` | One failed job; payload only at verbosity 3 |
| `POST` | `/api/jobs/failed/{id}/retry` | Retry one failed job |
| `POST` | `/api/jobs/failed/retry-all` | Retry every failed job in batches |
| `POST` | `/api/jobs/groups/{id}/retry` | Retry one failure group in batches |
| `POST` | `/api/jobs/failed/{id}/forget` | Delete one failed job |
| `POST` | `/api/jobs/queues/pause` | Pause one queue or every queue |
| `POST` | `/api/jobs/queues/continue` | Continue one queue or every queue |
| `POST` | `/api/jobs/restart` | Signal running workers to restart |
| `POST` | `/api/jobs/profile` | Set verbosity and density for this connection |

History, classes and runs return 404 when the current verbosity does not collect them.

Jobs routes run in the Laravel `web` group, so state-changing requests need a session and its CSRF token. The standalone UI sends `X-XSRF-TOKEN`. Scripts and other clients without a session get 403 on control routes. Generated apps write a CORS policy with no allowed paths, so browsers on another origin cannot read Jobs responses or complete a preflight. That policy covers every route of the app, not only Jobs. Login for the Jobs API remains with [API protection](../../work/issues/moox/user_api-protection_nvp9s.md).

## UI

[`packages/moox-jobs`](../../packages/moox-jobs/package.json) is the standalone Jobs UI. Laravel serves it at `/jobs`. The page reads `/api/jobs/snapshot` and stays live on `/api/jobs/stream`. Control requests include the session CSRF token. If the event stream fails, the page polls the snapshot. If a refresh fails, the last data stays visible with a notice. Lists of runs and failures refresh every five seconds.

A failure group opens its individual failures at `/jobs#failures?group=<id>`. Each failure shows its error, and its payload at verbosity 3.

The three density layouts share the same components. Individual puts runs and open failures first. Balanced shows compact rates, the flow chart and last runs. Throughput shows flow and monitoring health, queue drain, classes and failure groups, with details on the other tabs. Disabled capabilities leave no empty cards. Worker utilization, I/O wait and invented wait times are not shown.

Registration in a shared Admin Panel comes later. Gaps: [`STATUS.md`](../../STATUS.md).

## Current

Database and Redis modes, typed verbosity and density, shared snapshots, seven-day minute history, bounded runs, failure groups, REST control, the shared-hosting tick, `moox-jobs:work`, OS-native unit files and the standalone Jobs UI are in place. `just queue-worker` starts one platform worker. Jobs records every running `queue:work` process. Repeated `moox-test` sustained runs stayed within the 5 % throughput budget against a baseline without `JobsProvider`. SQS and Cloud remain backlog. Gaps: [`STATUS.md`](../../STATUS.md).
