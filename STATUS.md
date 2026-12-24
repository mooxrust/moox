# Status

This file is the tracked gap list for Moox Rust. Keep it current whenever a gap is closed or a new one appears. The operating contract stays in [`README.md`](README.md).

Read the priorities before treating an item as an incident. Local generate, rebuild, build, `just dev` and Herd are the current working path.

## How to read this list

| Priority | Meaning |
| --- | --- |
| 1 | Breaks the current local factory. Empty means generate, rebuild, build, packages, crates and apps work. |
| 2 | Current workflow notes. Useful, not an outage. |
| 3 | Product work: frontends, further crates, the first real project. |
| 4 | Installation and public exposure. Not ready, and not safe yet. |
| Backlog | Named later work. Below priority 4. |

A new agent should start at priority 1. Do not treat priority 4 or Backlog as a broken local setup.

## In place

- Fresh clone loads the Cargo workspace. `apps/` tracks only `apps/README.md`.
- Blueprints, crates, packages and generated apps can be generated, rebuilt and built.
- `herd.yml` is generated from the blueprint `APP_URL` and stays out of Git.
- Generated apps start directly through Laravel Rust's `app::configure().run()`. `xtask` is only used for monorepo development.
- [`moox-test`](crates/moox-test/README.md) is the first fullstack slice: crate REST for status, posts and tags, MiniJinja shell, TanStack Router admin with resource lists.
- [`datio-worker`](blueprints/datio-worker/README.md) is the first real product attempt: four registry source crates, derived modes, dashboard REST in [`datio-core`](crates/datio-core/README.md), a TanStack admin, and `just queue-worker` / `just scheduler`. The generated app currently points at the live `worker` database. `worker.test` still serves the previous Worker app.
- [`moox-jobs`](crates/moox-jobs/README.md) implements database and Redis modes, status on that backend, typed verbosity and density, shared snapshots, seven-day minute history, bounded runs, failure groups, REST control, the shared-hosting tick, `moox-jobs:work`, OS-native unit files and the standalone Jobs UI at `/jobs` with SSE and polling fallback. Moox currently starts one worker per platform; Jobs records every `queue:work` process. The operating contract for Moox Schedule is in [`crates/moox-schedule/README.md`](crates/moox-schedule/README.md).
- [`moox-schedule`](crates/moox-schedule/README.md) writes OS-native scheduler units through `moox-schedule:supervise`. The unit keeps `schedule:work` alive with `APP_ENV=production`.
- Generate disables Laravel Rust Inertia and strips skeleton Inertia files, middleware, npm packages and `INERTIA_*` env keys.
- Generate copies blueprint `database/seeders` into the app when that directory exists.

## Priority 1 — current factory

No open gaps. Local generate, rebuild, build, package builds and crate builds are the working baseline.

## Priority 2 — current workflow notes

- After a blueprint edit, run `just generate <app>`. `just build` creates a missing app. It does not refresh an existing app. `just dev` does not watch `blueprints/`.
- There is no CI and no root license file.
- The [README tech stack](README.md#tech-stack) is the target. Still unwired: utoipa, Scalar, Query Builder, the Spatie crates, Laravel Search, pgvector, Meilisearch, Laravel OpenTelemetry, TanStack Form/Table/Virtual/Store/DB, Orval, Lucide, Recharts, Gutenberg, Unpoly, Motion, website React islands, SSE, `@shadcn/lint` and the [Unsorted](README.md#unsorted) stack entries. MiniJinja currently serves the admin shell HTML. Moox packages still call Vite, not `vp`.
- The previous Worker app still has launchd, systemd and Docker process files under `/Users/alf/Herd/worker/deploy`.
- `just test` runs `datio-worker` tests against `datio_worker` so they do not refresh the live `worker` database.
- `GET /api/sources` reads only the small persisted Datio source/status/metric/progress tables. The four source-owned collectors populated all snapshots successfully; live verification returned HTTP 200 in about 56 ms. Import workers do not share the bounded collector pool.
- Live Datio runs one OS-native queue worker and one OS-native scheduler: launchd agent `com.moox.jobs.datio-worker` starts `moox-jobs:work` for `datio-status,default,packagist,crates-io,go,npm` with concurrency 8, and `com.moox.schedule.datio-worker` starts `schedule:work`. Status collection has priority over bulk queues. Four slots were measured to be too few for six queues: long jobs held them while npm, last in the order, waited; these jobs wait on HTTP, not on CPU. The slot count is part of the import pace ([Datio Worker — Pace](blueprints/datio-worker/README.md#pace)). Both units set `APP_ENV=production`. Herd serves the dashboard and does not start a second queue worker. `just queue-worker` and `just scheduler` still start those processes manually. Generate keeps the live `.env` and omits Herd `dev:queue` while the worker unit file exists.

## Priority 3 — product

- Product crates `moox-core`, `moox-ai` and `moox-hub` do not exist. Datio currently sits on Laravel Rust. Shared product behaviour such as REST belongs in Moox, not in a Datio-only crate.
- [`moox-jobs`](crates/moox-jobs/README.md) serves Overview, Queues, Jobs, Failures, Workers, Classes and Health at `/jobs`. The settings gear can switch density immediately and verbosity after a data-loss confirmation. Admin Panel registration and the shared shell stay open. Laravel 0.5 has no global dispatch event, so incoming stays estimated unless a source reports a confirmed total. SQS and Cloud are backlog. Further Jobs settings stay later work.
- [`moox-jobs`](crates/moox-jobs/README.md) still has open UI and operator topics: translations, modals, messages and toasts, and notification or mail. The Jobs UI is English only. Confirm dialogs and action toasts exist as a first slice. There is no notification or mail path for failures, stale workers or monitoring incidents.
- [`moox-jobs`](crates/moox-jobs/README.md) has no UX or UI tests for extreme layout cases such as very long queue names, fat data, overflow, wrapping and dense tables.
- [`moox-schedule`](crates/moox-schedule/README.md) implements OS-native scheduler units. UI- and database-managed scheduled tasks, Spatie Schedule Monitor as the expected history store, and the shared-hosting scheduler URL are unimplemented.
- Generated apps other than `moox-test` and `datio-worker` are Laravel Rust skeletons.
- Automatic REST registration, MiniJinja website cache, prewarming, Unpoly, Motion and React islands are missing. Jobs uses SSE at `/api/jobs/stream`. The rest of the admin stack still has no shared SSE layer.
- Generated Laravel apps other than `moox-test` keep a skeleton Vite+ frontend, npm and `package-lock.json`. Crate UIs live in `packages/*` with pnpm. Moox packages call Vite directly; they do not use the `vp` CLI yet.
- `just check`, `just test` and `just lint` cover the Cargo workspace and `packages/*`. They do not cover the generated app frontends.
- [`packages/moox-test`](packages/moox-test/package.json) and [`packages/moox-webshell`](packages/moox-webshell/package.json) declare `build` and `typecheck`. The shell also declares `dev`. Neither package has `lint`, `test` or `format` scripts, so those gates skip them.
- Admin packages still share the shell stylesheet. A separate UI package can come later.
- Generic per-app feature composition is not implemented. Datio now uses explicit role registration and ENV-configured identity; Worker, Central, API and Web all install Datio Core without Core depending on source crates.
- [`datio-core`](crates/datio-core/README.md) owns the standardized `datio.sources`, `source_statuses`, `source_metrics` and `source_progress` contract. Source crates own registration, metadata and collection. Snapshot writes are atomic, platform-scoped, preserve last-good data on errors, and distinguish collection health from source sync health. Percentages and ETAs are nullable and calculated from measured work rather than fixed throughput assumptions.
- Source collectors currently reconcile several catalog counts in background. Further transaction-maintained counters and collection-cost tuning can be added inside the individual sources as their sizes grow; never move reconciliation back into HTTP.
- The Datio dashboard is an island: [`packages/datio-webshell`](packages/datio-webshell/package.json) is a second shell beside [`packages/moox-webshell`](packages/moox-webshell/package.json). That split was acceptable for this first slice. Later work puts Datio into the same application shell as the other Moox packages.
- Datio Core owns the platform/Core and source-observation API. Shared transport, authentication and UI infrastructure can move into Moox without moving source-specific collection out of its owning crate.
- Parametrizable fetch and transform jobs are not in a worker core. Moox PHP already splits this as [`moox/connect`](https://github.com/mooxphp/moox/) and [`moox/transform`](https://github.com/mooxphp/moox/): Connect fetches API data, Transform maps records. The Rust equivalents do not exist. Source crates still hold per-registry jobs, clients and schema.
- npm download history back to 2015-01-10 is not backfilled yet. Daily readings are kept per package and day in `npm_registry.package_downloads` from 2026-12-24 on; the `range` endpoint that would fetch the years before that is unused.
- crates.io now compares index trees from the saved commit (or dump timestamp) to the fetched head and retrieves missing snapshot refs from the archive. A live squash recovery has not been verified. On 2026-12-24 the dump-format and missing-download-day migrations were applied to `worker`, the 2026-12-23 snapshot was imported successfully (420,634 crates, 4,179,172 versions, 49,091,344 dependencies), and the rebuilt release worker and scheduler were restarted. Catch-up uses bounded jobs, sparse-index concurrency and per-crate failure isolation; archive backfill uses parallel CDN downloads with retries and transactional daily checkpoints. Dump imports refresh catalog planner statistics to avoid stale full-catalog scans for pending versions. Catch-up is running; full history through 2014-11-11 remains outstanding. Nine source tests and strict Clippy pass.
- crates.io fell behind because the daily `ImportDump` was failing: crates.io added the `notable_files` column to `versions.csv`, and the importer required an exact match against two hardcoded header layouts, so every dump since was rejected and the 1-request-per-second change log (which the README notes takes months for a full pass) was the only thing keeping the catalog current. The importer now accepts any header that still contains every column it reads, imports unknown new columns into auto-created `text` columns, and validates column names as safe identifiers, so a future crates.io column addition no longer aborts the nightly catch-up. Column-layout parsing has unit tests.
- Three sources treated a permanently unavailable upstream record as a job error, so a batch failed, its items were never marked checked, the same batch was selected again, and the queue regenerated the same failures forever. All 1,956 failed jobs on 2026-12-24 came from this one pattern. Fixed per source: Go treats the proxy's `403` (a withheld module path) as absent like `404`/`410` — a single such module had blocked the whole module-detail pipeline since 2026-12-23 20:31; Packagist marks a package deleted on a `404` metadata response and reads a response that omits the package as "no versions", matching the empty array it already accepted; npm's bulk download endpoint treats `404` as "no statistics" like the single-package call, so one package without statistics no longer aborts a batch of 128. Each fix has a regression test that fails without it. When adding a source, decide explicitly for every upstream status whether it is transient (retry) or permanent (record and move on); only transient failures belong in `failed_jobs`.
- Job timeouts have to cover the client's retry budget, not just one request: Packagist's `FetchPackage` had no timeout and ran in the one-minute default while its client may spend three retries with a 30-second transport timeout each, so a slow Packagist on 2026-12-24 killed jobs mid-request. Every fetching Packagist job now has a three-minute timeout, and Go's two batch jobs got ten minutes to match their larger batches. When adding a job, check its timeout against what its client is allowed to spend.
- A single failed job used to degrade a whole source for 15 minutes even when the source kept working: Packagist showed `job_failed` on 2026-12-24 at 20:59 although it had synced again at 21:03 and 741 of its package jobs had succeeded in the same window. `observe_queue` now raises the signal only while the failure is both recent and not yet followed by a success; the history in `last_error_at` is unchanged. Covered by a test that fails without the fix.
- Restarting the queue worker costs every running job one try, so four deploy restarts within an hour on 2026-12-24 pushed crates.io's 17-minute `RefreshDownloadArchive` past its three tries; the failure at 20:41 came from the deploys, not from the job. Noted with the restart procedure in [Datio Worker — Pace](blueprints/datio-worker/README.md#pace).
- Old failed jobs were deleted on 2026-12-24 after checking that no work is lost: payload-less jobs are re-dispatched from database state, and Packagist's per-package jobs are re-selected through `details_fetched_at` with a six-hour `details_queued_at` window. Rate limits (npm `429`) and Packagist mirror lag still fail as transient by design.
- Go, Packagist and npm otherwise still run their pre-rework jobs; their READMEs describe the planned state. Each source README carries its own date line and known issues, so the gaps are tracked there rather than as one line here.
- The four source READMEs were audited against the running code on 2026-12-24 and the four gaps found were closed: Packagist's `DeriveDependents` is registered in the production scheduler (daily, offset 23), Go records a missing manifest as `manifest_status='unavailable'` instead of deleting the indexed version, the Go proxy client retries 429 and 5xx, and npm reads the previous day instead of the week. What remains open per source is in each README's known issues.
- The import pace is capped by this installation, not by the registries, and is meant to rise when its line is replaced. [Datio Worker — Pace](blueprints/datio-worker/README.md#pace) is the single place for the reason, the caps, the measurements behind them and what to change afterwards; the source READMEs and both `.env` files point at it and must not repeat it.
- Before 2026-12-24 the pace was far below the line: npm fetched 40 packuments a minute (ETA 140 days for 4.6 million pending) and Go fetched module details strictly sequentially (ETA 21 days). Raising batch size and in-job concurrency alone changed almost nothing, because neither was the binding limit: the npm job did 400 packuments in 17 seconds but only ran five times in twenty minutes, since four worker slots served six queues, `npm` is last in that order, and `RefreshDownloads` held one slot for its full ten-minute timeout on every run. Fixed together: worker slots 4 → 8, `RefreshDownloads` bounded by a four-minute work budget instead of running into its timeout, a `429` ends a download run instead of failing the job, requests kept in flight individually instead of in waves, and a batch no longer loses the records it already fetched when one request in it fails. Twelve runs of each job in twelve minutes with no failures afterwards; the resulting rates are in [Datio Worker — Pace](blueprints/datio-worker/README.md#pace).
- Whether Go needs a `go.mod` for all 67.8 million indexed versions or only the most recent ones per module is undecided. The full history is a multi-week run at any polite pace.
- npm download coverage is staggered by traffic instead of swept daily: a package with at least 100 downloads a day is read once per UTC day, every other package every 30 days, and a package never read is due at once. A daily pass over all 4.77 million packages would be about two million requests a day, because 41 % are scoped and cannot be bundled.
- [`packages/datio-worker`](packages/datio-worker/package.json) and [`packages/datio-webshell`](packages/datio-webshell/package.json) declare `build` and `typecheck`. The shell also declares `dev`. Neither package has `lint`, `test` or `format` scripts, so those gates skip them.

## Priority 4 — installation and exposure

- `just build` compiles release binaries. Packaging and installation outside the development workspace are not implemented.
- Do not expose the apps: APIs are open, and auth, session hardening and CSRF are not in place.
- Scheduler shared-hosting supervision is not implemented. OS-native units are written by `moox-schedule:supervise`. The contract is one scheduler per platform, with OS-native, manual and shared-hosting modes in [`moox-schedule`](crates/moox-schedule/README.md). Installed platforms cannot depend on monorepo `xtask` for those units. Windows stays secondary. Queue worker units are written by `moox-jobs:supervise`.

## Backlog

Named later work. Not the current path.

- [`moox-jobs`](crates/moox-jobs/README.md) SQS mode is not yet. Jobs live in Amazon SQS. Failed jobs stay in `failed_jobs` unless discarded. The platform runs `queue:work`. Differences from Cloud: [`moox-jobs` SQS and Cloud](crates/moox-jobs/README.md#sqs-and-cloud).
- [`moox-jobs`](crates/moox-jobs/README.md) Cloud mode is not yet. Laravel Cloud managed queues are SQS-backed. Cloud provisions queues, stores failed jobs in its dashboard, and scales workers. Differences from SQS: [`moox-jobs` SQS and Cloud](crates/moox-jobs/README.md#sqs-and-cloud).

## Maintenance

When work closes a gap, remove or rewrite the matching entry in the same change. When work opens a gap, add it here under the right priority. Do not leave the list only in chat, a canvas or a local note.
