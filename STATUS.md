# Status

This file is the tracked gap list for Moox Rust. Keep it current whenever a gap is closed or a new one appears. The operating contract stays in [`README.md`](README.md).

Read the priorities before treating an item as an incident. Local generate, rebuild, build, `just dev` and Herd are the current working path. Self-evolving release work is a later vision.

## How to read this list

| Priority | Meaning |
| --- | --- |
| 1 | Breaks the current local factory. Empty means generate, rebuild, build, packages, crates and apps work. |
| 2 | Current workflow notes. Useful, not an outage. |
| 3 | Product work: frontends, further crates, the first real project. |
| 4 | Deploy and public exposure. Not ready, and not safe yet. |
| 5 | Self-evolving architecture. Future vision, not today's operating path. |
| Backlog | Named later work. Below priority 5. |

A new agent should start at priority 1. Do not treat priority 4, 5 or Backlog as a broken local setup.

## In place

- Fresh clone loads the Cargo workspace. `apps/` tracks only `apps/README.md`.
- Blueprints, crates, packages and generated apps can be generated, rebuilt and built.
- `herd.yml` is generated from the blueprint `APP_URL` and stays out of Git.
- [`moox-runtime`](crates/moox-runtime/README.md) implements `--moox-validate`, readiness and `APP_BASE_PATH`. The crate does not depend on `xtask`.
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
- Live Datio runs one OS-native queue worker and one OS-native scheduler: launchd agent `com.moox.jobs.datio-worker` starts `moox-jobs:work` for `datio-status,default,packagist,crates-io,go,npm` with concurrency 4, and `com.moox.schedule.datio-worker` starts `schedule:work`. Status collection has priority over bulk queues. Both units set `APP_ENV=production`. Herd serves the dashboard and does not start a second queue worker. `just queue-worker` and `just scheduler` still start those processes manually. Generate keeps the live `.env` and omits Herd `dev:queue` while the worker unit file exists.

## Priority 3 — product

- Product crates `moox-core`, `moox-ai` and `moox-hub` do not exist. Datio currently sits on Laravel Rust and [`moox-runtime`](crates/moox-runtime/README.md). Shared product behaviour such as REST belongs in Moox, not in a Datio-only crate.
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
- The shared-hosting scheduler URL is documented in [`moox-schedule`](crates/moox-schedule/README.md) and not implemented. OS-native units come from `moox-schedule:supervise`. `just deploy` already uses launchd on macOS and systemd user services on Linux for the web app. That path is monorepo `xtask`. Windows remains secondary.
- npm download history back to 2015-01-10 is not stored yet.
- crates.io now compares index trees from the saved commit (or dump timestamp) to the fetched head and retrieves missing snapshot refs from the archive. A live squash recovery has not been verified. On 2026-12-24 the dump-format and missing-download-day migrations were applied to `worker`, the 2026-12-23 snapshot was imported successfully (420,634 crates, 4,179,172 versions, 49,091,344 dependencies), and the rebuilt release worker and scheduler were restarted. Catch-up uses bounded jobs, sparse-index concurrency and per-crate failure isolation; archive backfill uses parallel CDN downloads with retries and transactional daily checkpoints. Dump imports refresh catalog planner statistics to avoid stale full-catalog scans for pending versions. Catch-up is running; full history through 2014-11-11 remains outstanding. Nine source tests and strict Clippy pass.
- The four source crates still need to be checked against their READMEs in live operation. Current text in those READMEs is ahead of the running jobs.
- [`packages/datio-worker`](packages/datio-worker/package.json) and [`packages/datio-webshell`](packages/datio-webshell/package.json) declare `build` and `typecheck`. The shell also declares `dev`. Neither package has `lint`, `test` or `format` scripts, so those gates skip them.

## Priority 4 — deploy and exposure

Deploy is not a finished product step. The current apps are a local factory and a fullstack slice.

- Do not treat `just deploy` as ready for real use.
- Do not expose the apps: APIs are open, and auth, session hardening and CSRF are not in place.
- Windows self-deployment is not supported.
- Scheduler shared-hosting supervision is not implemented. OS-native units are written by `moox-schedule:supervise`. The contract is one scheduler per platform, with OS-native, manual and shared-hosting modes in [`moox-schedule`](crates/moox-schedule/README.md). Installed platforms cannot depend on monorepo `xtask` for those units. Windows stays secondary. Queue worker units are written by `moox-jobs:supervise`.

## Priority 5 — self-evolving architecture

This is the later factory vision in [`README.md`](README.md#self-evolving-architecture): build a [candidate](README.md#nomenclature), validate it, then promote it to live. It is not the current daily path. Local work uses generate, rebuild, `just dev` and Herd, with `.env` in the generated app directory.

The commands exist as a prototype. They are unfinished, and that is expected.

- A candidate is the next release copy under `apps/<app>/build/candidate/`. Live is `apps/<app>/live/`.
- `just build` stages `public/`, `resources/`, `lang/`, `database/` and `storage/` into the candidate. It does not copy `.env`.
- After promotion, the process starts in `live/`. Laravel reads `.env` from that start directory. Production is supposed to load `apps/<app>/runtime.env` instead. Generate does not create that file, and there is no template. Without it, a live start has no blueprint `APP_KEY`, `DATABASE_URL` or `APP_URL`.
- The source fingerprint uses `git ls-files`. Generated apps and the local `Cargo.lock` are gitignored, so edits to a generated `app.rs` or to resolved crate versions do not invalidate build or validation.
- Validation boots the candidate and checks `public/` and `resources/views`. Module registration, assets and crate-specific smoke tests are not part of the current runtime check.
- The Moox AI harness is missing. Build, validate and deploy stay a manual `just` workflow.
- `MOOX_DATA_DIR` is the documented persistent data directory. Laravel still writes storage under the release path.
- A Sources table plus parametrizable jobs in a worker core, or in Rust versions of Moox Connect and Moox Transform, may shrink or remove per-source crates. That is a later shape, not the current crate layout.

Leave this priority until product work and a real deploy story exist. Do not stop local generate, rebuild or Herd work because of these items.

## Backlog

Named later work. Not the current path.

- [`moox-jobs`](crates/moox-jobs/README.md) SQS mode is not yet. Jobs live in Amazon SQS. Failed jobs stay in `failed_jobs` unless discarded. The platform runs `queue:work`. Differences from Cloud: [`moox-jobs` SQS and Cloud](crates/moox-jobs/README.md#sqs-and-cloud).
- [`moox-jobs`](crates/moox-jobs/README.md) Cloud mode is not yet. Laravel Cloud managed queues are SQS-backed. Cloud provisions queues, stores failed jobs in its dashboard, and scales workers. Differences from SQS: [`moox-jobs` SQS and Cloud](crates/moox-jobs/README.md#sqs-and-cloud).

## Maintenance

When work closes a gap, remove or rewrite the matching entry in the same change. When work opens a gap, add it here under the right priority. Do not leave the list only in chat, a canvas or a local note.
