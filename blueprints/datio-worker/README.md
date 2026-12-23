# Datio Worker

Generated Laravel Rust application `datio-worker`.

- Domain: `worker.datio.test`
- Local port: `8105`
- Development database: `datio_worker`
- Live database after cutover: `worker`

The generated `.env` starts on `datio_worker`. After cutover it points at the existing `worker` database. `worker.test` can later move to this app.

## Processes

Herd serves the dashboard. Queue workers and the scheduler run as independent processes:

```sh
just queue-worker datio-worker default
just queue-worker datio-worker packagist
just queue-worker datio-worker crates-io
just queue-worker datio-worker go
just queue-worker datio-worker npm
just scheduler datio-worker
```

Exactly one worker per queue. `APP_ENV=production` is set for those processes so the scheduler, not local ticks, dispatches the recurring jobs.
