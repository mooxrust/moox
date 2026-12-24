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

The worker serves the queues `datio-status,default,packagist,crates-io,go,npm` with concurrency 4. Status collection is first in the list, so bulk queues do not starve it.

`just queue-worker` starts one platform worker through `moox-jobs:work`. `just scheduler` starts `schedule:work`. Both set `APP_ENV=production` so the scheduler, not local ticks, dispatches the recurring jobs. Live Datio keeps those processes alive as the launchd agents `com.moox.jobs.datio-worker` and `com.moox.schedule.datio-worker`.
