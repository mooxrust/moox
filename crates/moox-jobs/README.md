# Moox Jobs

Core crate for queues, workers, jobs, status and control. Every Moox platform includes it by default. The crate also runs on its own, without Moox Core or [`moox-schedule`](../moox-schedule/README.md).

Register `moox_jobs::JobsProvider` in the application `app.rs`. The crate ships status migrations, REST, the shared-hosting tick, the worker commands and the standalone Jobs UI at `/jobs`.

## Scope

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

Laravel creates `jobs`, `failed_jobs` and the batch tables. Moox Jobs creates `moox_jobs_workers` and `moox_jobs_runs` for database mode, and Redis keys `moox:jobs:workers` and `moox:jobs:runs` for Redis mode.

### SQS and Cloud

Cloud managed queues are backed by SQS. Both drivers use the Laravel `sqs` feature, FIFO queues and payload overflow. The operating differences are:

| | SQS | Cloud |
| --- | --- | --- |
| Queues | the host creates SQS queues and sets IAM and queue URLs | Cloud provisions the queues |
| Failed jobs | `failed_jobs` in the app database, unless discarded | Laravel Cloud dashboard |
| Worker | the platform runs `queue:work` | Cloud starts, scales and rolls workers |
| Status and control | Moox Jobs reads SQS and the app | Cloud dashboard already shows depth, throughput and failed jobs |

## One worker per platform

Each Moox platform runs one queue worker when the driver needs a worker. Queues, concurrency and rate limits stay in Laravel. The process count follows the platform, not the number of queues or sources.

`moox-jobs:work` starts that worker. It reads `MOOX_JOBS_QUEUES` and `MOOX_JOBS_CONCURRENCY`, then runs `queue:work`. An empty queue list uses the connection default queue.

A second worker process is an explicit isolation choice for a job that would otherwise take the platform worker down.

`cloud` is the exception: Laravel Cloud runs and scales the workers.

## Supervision modes

Supervision is independent of the queue driver. The worker command stays the same.

| Mode | Who keeps the worker running |
| --- | --- |
| OS-native | `moox-jobs:supervise` writes a launchd agent on macOS or a systemd user unit on Linux. `--load` starts it. The installed platform owns those files |
| Manual | An operator, a container host, a panel, or a third-party supervisor that restarts `moox-jobs:work`, including by webhook |
| Shared hosting | A token-protected `GET /queue/work` runs one queue tick with `queue:work --max-jobs=1 --stop-when-empty` |

Shared hosting is implemented in this crate: `MOOX_JOBS_TICK_ENABLED`, `MOOX_JOBS_TICK_TOKEN` and `/queue/work?token=`. [`moox-schedule`](../moox-schedule/README.md) has a separate URL for the scheduler.

UI and API control pause, continue, retry, restart and failed jobs. They do not fork a long-running worker. CLI, OS or the tick URL execute the work.

`xtask` belongs to the monorepo. It generates, builds, validates and deploys apps in this repository. A Moox installation does not include `xtask`. OS-native worker units for an installed platform cannot depend on `xtask`.

Herd serves the local web app. Herd idle-stop is not a worker operating mode.

Windows supervision stays secondary.

## REST

| Method | Path | Does |
| --- | --- | --- |
| `GET` | `/api/jobs` | Mode, queue depth, oldest pending, workers, recent runs, failed count |
| `GET` | `/api/jobs/snapshot` | Overview plus the latest failed jobs |
| `GET` | `/api/jobs/stream` | SSE snapshot every two seconds |
| `GET` | `/api/jobs/failed` | Failed jobs |
| `POST` | `/api/jobs/failed/{id}/retry` | Retry one failed job |
| `POST` | `/api/jobs/failed/retry-all` | Retry every failed job |
| `POST` | `/api/jobs/failed/{id}/forget` | Delete one failed job |
| `POST` | `/api/jobs/queues/pause` | Pause one queue or every queue |
| `POST` | `/api/jobs/queues/continue` | Continue one queue or every queue |
| `POST` | `/api/jobs/restart` | Signal running workers to restart |

## UI

[`packages/moox-jobs`](../../packages/moox-jobs/package.json) is the standalone Jobs UI. Laravel serves it at `/jobs`. The page reads `/api/jobs/snapshot` and stays live on `/api/jobs/stream`. If the event stream fails, the page polls the snapshot.

The MVP overview shows pending, running, delayed, oldest pending, failed jobs, worker heartbeats, queue pause and continue, and retry or forget for failed jobs. Registration in a shared Admin Panel comes later. Gaps: [`STATUS.md`](../../STATUS.md).

## Current

Database and Redis modes, status on that backend, worker heartbeat, REST control, the shared-hosting tick, `moox-jobs:work`, OS-native unit files and the standalone overview UI are in place. `just queue-worker` starts one platform worker. SQS and Cloud remain backlog. Gaps: [`STATUS.md`](../../STATUS.md).
