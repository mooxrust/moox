# Datio Worker

Generated Laravel Rust application `datio-worker`.

- Domain: `worker.datio.test`
- Local port: `8105`
- Development database: `datio_worker`
- Live database after cutover: `worker`

The generated `.env` starts on `datio_worker`. After cutover it points at the existing `worker` database. Generate keeps that live `.env`. `worker.test` can later move to this app.

## Processes

`datio-worker` is a Moox platform. Worker and scheduler contracts: [`moox-jobs`](../../crates/moox-jobs/README.md), [`moox-schedule`](../../crates/moox-schedule/README.md).

Herd serves the dashboard. Manual starts are:

```sh
just queue-worker datio-worker
just scheduler datio-worker
```

The worker serves the queues `datio-status,default,packagist,crates-io,go,npm,github` with concurrency 4. Status collection is first in the list, so bulk queues do not starve it.

After migrate, the four registry harvest jobs fill `repositories.orders` from URLs already stored. GitHub then fetches pending `github.com` orders. Set `GITHUB_TOKEN` for the authenticated rate limit.

`just queue-worker` starts one platform worker through `moox-jobs:work`. `just scheduler` starts `schedule:work`. Both set `APP_ENV=production` so the scheduler, not local ticks, dispatches the recurring jobs. Live Datio keeps those processes alive as the launchd agents `com.moox.jobs.datio-worker` and `com.moox.schedule.datio-worker`.

## Pace

**None of the registries publishes a rate limit that would explain the import
pace. The cap is this installation: the machine runs on a 30 Mbit/s DSL line
that the household shares. A replacement is planned, and the pace is meant to
go up with it.** Everything below is an environment variable, so that is an
`.env` change and a restart, not a rebuild.

| Variable | Default | Caps |
|---|---|---|
| `MOOX_JOBS_CONCURRENCY` | `8` | Jobs the one worker runs at a time, across all seven queues |
| `NPM_CONCURRENCY` | `20` | npm requests in flight |
| `NPM_PACKUMENTS_PER_JOB` | `1200` | Packuments per `FetchPackages` run |
| `GO_CONCURRENCY` | `24` | Go proxy requests in flight |
| `GO_MODULES_PER_JOB` | `1200` | Modules per `FetchModuleDetails` run |
| `GO_VERSIONS_PER_JOB` | `2000` | Versions per `FetchManifests` run |

Raising `MOOX_JOBS_CONCURRENCY` means regenerating the launchd unit
(`moox-jobs:supervise`) and restarting it, because the unit carries the value.
Restarting the worker costs every running job one try, so a deploy during a
long job such as crates.io's 17-minute `RefreshDownloadArchive` can push it
past its three tries.

Measured on 2026-12-24 with 800 packuments and 480 versions per job. The defaults
above were raised on 2026-12-29, see the pace sections of the sources:

| | Per request | Rate | Line share | Remaining work |
|---|---|---|---|---|
| npm packuments | 9.4 KB gzipped | 800/min | ~125 KB/s | 4.6 M, about 4 days |
| Go `.mod` + `.info` | 305 bytes | 577 versions/min | ~3 KB/s | 67.5 M, about 80 days |
| Go module details | — | 1,200/min | — | 2.9 M, about 2 days |

Together under 4 % of the line, with the worker under a third utilised. So the
next ceiling is not the connection: for npm it is the write volume (a package
carries 67 versions on average), for Go the sheer request count (two per
version, 136 million for the full history), and for both the worker slots —
raising a per-job batch past what fits in its minute gains nothing.

Packagist and crates.io are not in the table: Packagist runs against a
published API limit and crates.io against a published one request per second,
so their pace is theirs, not ours. How each source spends its share is with the
source: [npm](../../crates/datio-source-npm/README.md#pace),
[Go](../../crates/datio-source-go/README.md#pace).
