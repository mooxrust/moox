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

A new agent should start at priority 1. Do not treat priority 4 or 5 as a broken local setup.

## In place

- Fresh clone loads the Cargo workspace. `apps/` tracks only `apps/README.md`.
- Blueprints, crates, packages and generated apps can be generated, rebuilt and built.
- `herd.yml` is generated from the blueprint `APP_URL` and stays out of Git.
- [`moox-runtime`](crates/moox-runtime/README.md) implements `--moox-validate`, readiness and `APP_BASE_PATH`.
- [`moox-test`](crates/moox-test/README.md) is the first fullstack slice: crate REST for status, posts and tags, MiniJinja shell, TanStack Router admin with resource lists.
- [`datio-worker`](blueprints/datio-worker/README.md) is the first real product: four registry sources, derived modes, dashboard REST in [`datio-core`](crates/datio-core/README.md), TanStack admin, and `just queue-worker` / `just scheduler`. After cutover the generated app uses the live `worker` database.
- Generate disables Laravel Rust Inertia and strips skeleton Inertia files, middleware, npm packages and `INERTIA_*` env keys.
- Generate copies blueprint `database/seeders` into the app when that directory exists.

## Priority 1 — current factory

No open gaps. Local generate, rebuild, build, package builds and crate builds are the working baseline.

## Priority 2 — current workflow notes

- After a blueprint edit, run `just generate <app>`. `just build` creates a missing app. It does not refresh an existing app. `just dev` does not watch `blueprints/`.
- There is no CI and no root license file.
- The [README tech stack](README.md#tech-stack) is the target. Still unwired: utoipa, Scalar, Query Builder, the Spatie crates, Laravel Search, pgvector, Meilisearch, Laravel OpenTelemetry, TanStack Form/Table/Virtual/Store/DB, Orval, Lucide, Recharts, Gutenberg, Unpoly, Motion, website React islands, SSE, `@shadcn/lint` and the [Unsorted](README.md#unsorted) stack entries. MiniJinja currently serves the admin shell HTML. Moox packages still call Vite, not `vp`.

## Priority 3 — product

- Product crates `moox-core`, `moox-ai` and `moox-hub` do not exist.
- Generated apps other than `moox-test` and `datio-worker` are Laravel Rust skeletons.
- Automatic REST registration, MiniJinja website cache, prewarming, Unpoly, Motion, React islands and SSE are missing.
- Generated Laravel apps other than `moox-test` keep a skeleton Vite+ frontend, npm and `package-lock.json`. Crate UIs live in `packages/*` with pnpm. Moox packages call Vite directly; they do not use the `vp` CLI yet.
- `just check`, `just test` and `just lint` cover the Cargo workspace and `packages/*`. They do not cover the generated app frontends.
- [`packages/moox-test`](packages/moox-test/package.json) and [`packages/moox-webshell`](packages/moox-webshell/package.json) declare `build` and `typecheck`. The shell also declares `dev`. Neither package has `lint`, `test` or `format` scripts, so those gates skip them.
- Admin packages still share the shell stylesheet. A separate UI package can come later.
- Per-app feature or platform-specific composition is not implemented.
- npm download history back to 2015-01-10 is not stored yet.
- The crates.io Git index catch-up after a squash still falls back to a short `HEAD` window when the previous commit is gone.
- Queue workers currently run with `just queue-worker` and `just scheduler`. They are not installed as launchd agents.
- [`packages/datio-worker`](packages/datio-worker/package.json) and [`packages/datio-webshell`](packages/datio-webshell/package.json) declare `build` and `typecheck`. The shell also declares `dev`. Neither package has `lint`, `test` or `format` scripts, so those gates skip them.

## Priority 4 — deploy and exposure

Deploy is not a finished product step. The current apps are a local factory and a fullstack slice.

- Do not treat `just deploy` as ready for real use.
- Do not expose the apps: APIs are open, and auth, session hardening and CSRF are not in place.
- Windows self-deployment is not supported.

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

Leave this priority until product work and a real deploy story exist. Do not stop local generate, rebuild or Herd work because of these items.

## Maintenance

When work closes a gap, remove or rewrite the matching entry in the same change. When work opens a gap, add it here under the right priority. Do not leave the list only in chat, a canvas or a local note.
