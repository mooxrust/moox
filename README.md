# Moox Rust

[Moox PHP](https://github.com/mooxphp/moox/) is a Laravel PHP and Filament framework with nearly 100 packages. Moox Rust is a greenfield reimplementation on Laravel Rust. It starts as an AI-driven software factory: humans and Moox AI use the same `just` and `xtask` commands.

This README is the operating entry for the repository. Nested contracts:

- [`apps/README.md`](apps/README.md) — generated apps
- [`blueprints/README.md`](blueprints/README.md) — app plans, domains, ports, databases
- [`crates/README.md`](crates/README.md) — shared Rust and module metadata
- [`packages/README.md`](packages/README.md) — frontend packages
- [`crates/moox-runtime/README.md`](crates/moox-runtime/README.md) — process, validation and readiness
- [`crates/moox-jobs/README.md`](crates/moox-jobs/README.md) — queues, workers, jobs, status and control
- [`crates/moox-schedule/README.md`](crates/moox-schedule/README.md) — scheduled tasks
- [`STATUS.md`](STATUS.md) — current gaps
- [`AGENTS.md`](AGENTS.md) — agent entry

## Project Status

Current gaps live in [`STATUS.md`](STATUS.md).

## Nomenclature

| Term | Description |
| --- | --- |
| Moox | Brand for the ecosystem |
| Datio | Brand for static data and API services |
| Laraverse | Brand for Laravel package search |
| Moox PHP | Laravel PHP based framework |
| Moox Rust | Laravel Rust based framework |
| App | Generated, executable Rust application under `apps/` |
| Platform | A Moox app in this repository. Names such as Datio or Alf still denote Moox platforms |
| Blueprint | Tracked plan for one generated app under `blueprints/` |
| Package | JavaScript / TypeScript package under `packages/` |
| Crate | Rust crate under `crates/` |
| Frontend | UI for website, admin or shell |
| Admin | Package for admin panels |
| Website | Package for website islands and assets |
| Shell | Host package that loads admin frontends |
| Suite | Apps that share a hyphen prefix, for example `datio-*` |
| Candidate | Next release copy under `apps/<app>/build/candidate/`. `just build` writes it, `just validate` checks it, `just deploy` later promotes it |
| Live | Currently promoted release under `apps/<app>/live/` |
| Resource | Migration, model, table, form and blocks |
| Block | Editor block with a website representation |
| Theme | Website templates, styles and assets |

## Conventions

Moox crates follow:

> API First. Headless by Design. Fullstack by Default.

Modularity is a core rule. A core crate such as Moox Jobs belongs to the platform and still runs on its own. Other crates may depend on it. It must stay usable without the rest of Moox.

Public websites follow:

> HTML First. Progressive Enhancement. Islands where needed.

Admin and AI use React, TanStack Router, Vite+, REST and SSE. Laravel serves the admin shell as a static SPA. Websites use MiniJinja, Tailwind CSS, Unpoly, server-rendered HTML, a static file cache, on-demand rendering and automatic prewarming, with optional interactive islands. The website asset toolchain remains open.

## Tech Stack

### Core Backend

| Technology | Purpose |
| --- | --- |
| [Rust](https://www.rust-lang.org/) | Memory-safe, high-performance systems programming. |
| [Tokio](https://tokio.rs/) | Async runtime. |
| [Axum](https://github.com/tokio-rs/axum) | HTTP router and server used by Laravel Rust. |
| [Laravel Rust](https://laravel.com/rust/docs) | Core application framework. |
| [utoipa](https://github.com/juhaku/utoipa) | Code-first OpenAPI 3 generation. |
| [Scalar](https://github.com/juhaku/utoipa/tree/master/utoipa-scalar) | OpenAPI UI served through `utoipa-scalar`. |
| [Spatie Laravel Query Builder (Rust)](https://spatie.be/docs/laravel-query-builder-rust) | Allowed filters, sorts and includes from API request parameters. |
| [PostgreSQL](https://www.postgresql.org/) | Primary database with JSONB and row-level security (RLS). |
| [Valkey](https://valkey.io/) or [Redis](https://redis.io/) | O(1) multi-domain permalink lookups, caching, sessions, and queues. |

### Core Permissions

| Technology | Purpose |
| --- | --- |
| [Spatie Laravel Permission (Rust)](https://spatie.be/docs/laravel-permission-rust) | Role-based access control (RBAC) with team and tenant scoping. |

### Core Localization

| Technology | Purpose |
| --- | --- |
| [Spatie Laravel Translatable (Rust)](https://spatie.be/docs/laravel-translatable-rust) | JSONB-based multilingual model attributes without separate translation tables. |

### Core Media

| Technology | Purpose |
| --- | --- |
| [Spatie Laravel Media Library (Rust)](https://spatie.be/docs/laravel-medialibrary-rust) | Media and asset management with local and S3-compatible storage. |
| [Spatie Image (Rust)](https://spatie.be/docs/image-rust) | Native image processing and transformations in Rust. |

### Core Auditing

| Technology | Purpose |
| --- | --- |
| [Spatie Laravel Activitylog (Rust)](https://spatie.be/docs/laravel-activitylog-rust) | Activity logging, model change tracking, and audit trails. |

### Core Search

| Technology | Purpose |
| --- | --- |
| [Laravel Search](https://laravel.com/rust/docs/search) | Full-text and later semantic search over models. Starts on the database engine. |
| [pgvector](https://github.com/pgvector/pgvector) | PostgreSQL extension for embedding columns and semantic search on the database engine. |
| [Meilisearch](https://www.meilisearch.com/) | Dedicated search engine written in Rust. Used for typo tolerance, ranking and facets. |

### Core Observability

| Technology | Purpose |
| --- | --- |
| [Laravel OpenTelemetry](https://laravel.com/rust/docs/tracing) | Request, query, job and cache traces exported over OTLP. |

### Frontend

Shared by the admin shell, crate UIs and server-rendered HTML.

| Technology | Purpose |
| --- | --- |
| [MiniJinja](https://github.com/mitsuhiko/minijinja) | HTML templates for websites, the admin shell and other Laravel views. |
| [TypeScript](https://www.typescriptlang.org/) | Typed sources for packages under `packages/`. |
| [Tailwind CSS](https://tailwindcss.com/) | Utility-first CSS for admin, shell and websites. |
| [Motion](https://motion.dev/) | Animation for React in the admin and vanilla JavaScript on websites. |
| [SSE](https://laravel.com/rust/docs/responses) | Server-sent events. Laravel returns `EventStream`; the browser listens with `EventSource`. |

### Frontend Admin

| Technology | Purpose |
| --- | --- |
| [React](https://react.dev/) | Component-based UI foundation. |
| [TanStack Router](https://tanstack.com/router) | Type-safe client routing for the admin SPA. |
| [Vite+](https://viteplus.dev/) | Admin and shell toolchain. Dev server, bundling and HMR run on Vite. |
| [TanStack Query](https://tanstack.com/query) | Server-state management, caching, and mutations. |
| [TanStack Form](https://tanstack.com/form) | Type-safe form state, validation, and submission. |
| [TanStack Table](https://tanstack.com/table) | Headless data tables and grids. |
| [TanStack Virtual](https://tanstack.com/virtual) | High-performance list and table virtualization. |
| [TanStack Store](https://tanstack.com/store) | Reactive client-state management. |
| [TanStack DB](https://tanstack.com/db) | Reactive data collections and synchronization. |
| [Orval](https://orval.dev/) | TypeScript API clients and TanStack Query hooks from OpenAPI. |
| [Base UI](https://base-ui.com/) | Accessible, unstyled UI primitives. |
| [shadcn/ui](https://ui.shadcn.com/) | Customizable design system components. |
| [Lucide](https://lucide.dev/) | Icon set used by shadcn/ui. |
| [Recharts](https://recharts.org/) | Declarative charts and data visualization. |

Missing components can be used from https://reui.io/ or https://diceui.com/.

[https://studio-admin.arhamkhnz.com/ ](https://studio-admin.arhamkhnz.com/)(Base UI) and https://shadcn-admin.netlify.app/ (Radix UI, old implementation) can be used as reference for table bulk actions, command palette etc. 

### Frontend Website

| Technology | Purpose |
| --- | --- |
| [Unpoly](https://unpoly.com/) | Progressive enhancement for links, forms, fragments and overlays on cached MiniJinja pages. |
| [React](https://react.dev/) | Heavy islands, loaded only on the island. |

Islands stay optional and only where Unpoly is not enough.

### Frontend CMS

| Technology | Purpose |
| --- | --- |
| [Gutenberg](https://github.com/WordPress/gutenberg) | Standalone visual block editor using `@wordpress/block-editor` and `@wordpress/block-library`. |

The packages exactly used will be defined later.

### Unsorted

| Technology | Purpose |
| --- | --- |
| [TimescaleDB](https://www.timescale.com/) | Time-series data on PostgreSQL. |
| [PostGIS](https://postgis.net/) | Spatial data on PostgreSQL. |
| [Apache AGE](https://age.apache.org/) | Property graph queries in PostgreSQL. |
| RDF triple store | Linked data, SPARQL and ontologies. Product still open. |
| [Spatie Laravel Backup (Rust)](https://spatie.be/docs/laravel-backup-rust) | Application file and database backups. |
| [Spatie Laravel CSP (Rust)](https://spatie.be/docs/laravel-csp-rust) | Content Security Policy headers. |
| [Spatie Laravel Feed (Rust)](https://spatie.be/docs/laravel-feed-rust) | Atom, RSS and JSON feeds. |
| [Spatie Laravel Health (Rust)](https://spatie.be/docs/laravel-health-rust) | Application health checks. |
| [Spatie Laravel Honeypot (Rust)](https://spatie.be/docs/laravel-honeypot-rust) | Spam protection for public forms. |
| [Spatie Laravel Markdown (Rust)](https://spatie.be/docs/laravel-markdown-rust) | Markdown rendering with heading anchors and highlighted code. |
| [Spatie Laravel Schedule Monitor (Rust)](https://spatie.be/docs/laravel-schedule-monitor-rust) | Scheduled task monitoring. |
| [Spatie Laravel Sitemap (Rust)](https://spatie.be/docs/laravel-sitemap-rust) | XML sitemaps. |
| [Spatie Laravel Suspicious Login (Rust)](https://spatie.be/docs/laravel-suspicious-login-rust) | Unusual login detection. |
| [Spatie Laravel Webhook Client (Rust)](https://spatie.be/docs/laravel-webhook-client-rust) | Receive signed webhooks. |
| [Spatie Laravel Webhook Server (Rust)](https://spatie.be/docs/laravel-webhook-server-rust) | Send signed webhooks. |
| [Spatie Laravel Package Tools (Rust)](https://spatie.be/docs/laravel-package-tools-rust) | Package registration for config, migrations, commands, views and routes. |
| [DuckDB](https://duckdb.org/) | Analytical queries beside PostgreSQL. |
| [kepler.gl](https://kepler.gl/) | Geospatial visualization. |
| [GeoDa](https://geodaai.github.io/) | Spatial statistics and analysis. |
| [Sigma.js](https://www.sigmajs.org/) | Graph visualization. |
| [JSON Forms](https://jsonforms.io/) | Schema-driven forms. [shadcn renderers](https://mksingh.dev/docs/jsonforms) as reference or dependency for the resource generator. |
| [Vercel AI SDK](https://ai-sdk.dev/) | Frontend chat protocol used with Laravel AI and [shadcn AI Elements](https://ui.shadcn.com/docs/ai-elements). |
| [OpenTelemetry Browser SDK](https://opentelemetry.io/docs/platforms/client-apps/web/) | Browser traces and logs. |
| [OpenTelemetry Node SDK](https://opentelemetry.io/docs/languages/js/) | Node traces, metrics and logs. |
| [three.js](https://threejs.org/) | 3D graphics. |
| [UI SDK](https://ui-sdk.dev/) | Agent-operable UI components. |

## Core Crates

Core crates ship with every Moox platform and stay independently usable. Nested contracts live in the crate READMEs.

| Crate | Purpose |
| --- | --- |
| [`moox-runtime`](crates/moox-runtime/README.md) | Process entry, `--moox-validate`, readiness and `APP_BASE_PATH` |
| [`moox-jobs`](crates/moox-jobs/README.md) | Queues, workers, jobs, status and control. Database and Redis are implemented. The standalone Jobs UI is at `/jobs`. SQS and Cloud are not yet |
| [`moox-schedule`](crates/moox-schedule/README.md) | Scheduled tasks from the UI and from the database |

## Repository

```text
mooxrust/
├── AGENTS.md
├── CLAUDE.md
├── README.md
├── STATUS.md
├── Cargo.toml
├── justfile
├── package.json
├── pnpm-workspace.yaml
├── pnpm-lock.yaml
├── rust-toolchain.toml
├── xtask/
├── blueprints/
├── crates/
├── packages/
└── apps/                 # generated, gitignored except README.md
```

Tracked sources of truth are blueprints, crates, packages, `xtask` and the root tooling files. `Cargo.lock` is local and gitignored. `pnpm-lock.yaml` is committed.

App names, domains and ports live in [`blueprints/README.md`](blueprints/README.md). Generate and rebuild live in [`apps/README.md`](apps/README.md).

## Tooling

| Tool | Managed by | Purpose |
| --- | --- | --- |
| xtask | Cargo workspace, monorepo only | Generate, build, develop, validate, deploy. Not part of a Moox installation |
| Vite+ | pnpm | Frontend bundling and HMR |
| TypeScript | pnpm | Type checking |
| [@shadcn/lint](https://github.com/shadcn-ui/lint) | pnpm | Agent-first lint rules for Tailwind design systems |
| MiniJinja | Cargo | HTML template rendering |
| notify | Cargo | Native file watching in xtask |

Install these globally:

| Tool | Purpose |
| --- | --- |
| Rust, Cargo, rustup, rustfmt, Clippy | Rust toolchain |
| Node.js 24+ and pnpm | Frontend workspace |
| just | Command interface |
| Git | Source identity and ignore rules |
| Laravel CLI | `laravel new --rust` during generate |
| PostgreSQL | App databases; generate creates missing databases with `psql -U postgres` |

Laravel Herd is optional on macOS for local HTTPS development. Linux and the core build/deploy workflow do not depend on Herd. Redis is expected by the generated Laravel skeletons.

## Installation

### macOS

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup component add rustfmt clippy
brew install node pnpm just git postgresql
```

Install the Laravel Rust CLI for the version used by the generated skeletons, currently `laravel-rust` 0.5. Then confirm the toolchain:

```bash
just tools
```

### Linux (Ubuntu / Debian)

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev curl git postgresql
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup component add rustfmt clippy
cargo install just --locked
```

Install Node.js 24 or newer, then `npm install -g pnpm`, and the Laravel CLI.

### Windows

Build, generate and local run are retained. Self-deployment is not supported.

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools
winget install OpenJS.NodeJS.LTS
winget install Git.Git
winget install Casey.Just
rustup component add rustfmt clippy
npm install -g pnpm
```

Select the Desktop development with C++ workload and a Windows SDK.

## Setup

```bash
git clone https://github.com/mooxrust/moox.git
cd moox
just tools
just setup
```

On a fresh checkout `apps/` contains only `apps/README.md`. `just setup` writes a local `Cargo.lock`, generates every missing app and runs `pnpm install`. Generate needs the Laravel CLI, a running PostgreSQL server and `psql`. Details: [`apps/README.md`](apps/README.md).

## Commands

| Command | Description |
| --- | --- |
| `just` | List commands |
| `just tools` | Show installed tool versions |
| `just setup` | Generate lockfile, apps and pnpm dependencies |
| `just generate [target]` | Create missing apps and refresh overlays |
| `just rebuild [target]` | Recreate generated apps from the current skeleton |
| `just build [target]` | Build release candidates |
| `just validate [target]` | Run quality gates and candidate smoke tests |
| `just deploy [target]` | Schedule validated deployments on macOS or Linux |
| `just dev [target]` | Watch sources and run selected apps |
| `just run [target]` | Build and run selected apps in release mode |
| `just check` | `cargo check` and package typecheck scripts |
| `just test` | Rust tests and package test scripts |
| `just lint` | rustfmt, Clippy and package lint scripts |
| `just format` | Format Rust and package sources |
| `just verify` | check, test and lint |
| `just migrate [app]` | Run migrations in one generated app |
| `just queue-worker [app]` | Local start of one platform queue worker through `moox-jobs:work`. The operating contract is [`moox-jobs`](crates/moox-jobs/README.md) |
| `just scheduler [app]` | Manual local start of one platform scheduler through `schedule:work`. The operating contract is [`moox-schedule`](crates/moox-schedule/README.md) |
| `just update` | Update Cargo and pnpm dependencies |
| `just clean` | Remove build artifacts |
| `just clean-cache` | Remove website HTML caches |
| `just clean-all` | Also remove package `node_modules` |
| `just tree [app]` | Show a Cargo dependency tree |
| `just metadata` | Show Cargo workspace metadata |
| `just herd-setup [target]` | Register generated apps with Herd on macOS |
| `just herd-status` | Show Herd sites, certificates and processes |

An exact app name takes precedence over a suite. Otherwise a suite selects names with the matching hyphen prefix, for example `datio` selects `datio-*`. Unknown targets fail. Without a target, commands use `all`.

`just check`, `just test` and `just lint` cover the Cargo workspace and the pnpm packages under `packages/*`. `moox-test` serves the Moox shell. Other generated Laravel apps keep a Vite+ frontend until that host is composed into their blueprints.

## Build

`build` resolves the selected apps with Cargo metadata, follows local crate dependencies, builds the enabled frontend packages described in [`crates/README.md`](crates/README.md), then compiles each binary. A successful release build stages the executable and runtime files in `apps/<app>/build/candidate/`. The live release is never built in place.

xtask writes `modules.json` into the build output and sets:

| Variable | Meaning |
| --- | --- |
| `MOOX_APP` | Selected application Cargo package name |
| `MOOX_MODULES_FILE` | Absolute path to the generated module manifest |
| `MOOX_BUILD_DIR` | App-specific generated output directory |
| `MOOX_RELEASE_DIR` | Candidate or live release directory at runtime |
| `MOOX_DATA_DIR` | Persistent app data, or disposable validation data |
| `MOOX_MODE` | `production` or `validation` where applicable |
| `MOOX_WORKSPACE_DIR` | Repository root for later Moox AI build commands |
| `MOOX_READY_FILE` | Production readiness marker |
| `MOOX_RUNTIME_ENV_FILE` | Optional production `runtime.env` outside the release |

xtask stages `public/`, `resources/`, `lang/`, `database/` and `storage/` into the candidate. Generated apps read runtime files from `APP_BASE_PATH`; see [`crates/moox-runtime/README.md`](crates/moox-runtime/README.md).

Cargo metadata is the workspace feature graph, not the exact per-invocation compile graph. Optional features unified through another workspace member can select extra modules. The current contract is the local-path monorepo. Remaining composition gaps are listed in [`STATUS.md`](STATUS.md).

`moox-test` registers its provider in the blueprint `app.rs` and serves the [`moox-webshell`](packages/moox-webshell/package.json) host with the [`moox-test`](packages/moox-test/package.json) admin package.

`datio-worker` registers the four source providers and [`datio-core`](crates/datio-core/README.md). Worker and scheduler contracts: [`moox-jobs`](crates/moox-jobs/README.md), [`moox-schedule`](crates/moox-schedule/README.md). App identity: [`blueprints/datio-worker/README.md`](blueprints/datio-worker/README.md).

Every Datio blueprint registers `datio-core` for ENV-configured platform identity,
the small Core ping and the shared source catalog/status tables. Source crates
register their own definitions and background collectors; Core has no dependencies
on their implementations. Dashboard requests read persisted observations only.
The data contract and commands are in the Datio Core README. Its worker UI remains
temporary until shared components and layouts replace the separate shells.

## Dev and run

- `just dev` compiles the chosen apps and starts temporary copies of their binaries so Cargo can replace the originals.
- `notify` watches app and crate sources plus website templates. Blueprint changes are applied by `just generate`, not by the watcher.
- Package `dev` scripts run through pnpm. Generated Laravel apps still carry their own Vite+ process for the skeleton frontend.
- A failed compile leaves the running backends in place. Concurrent xtask sessions for the same app are unsupported.
- `just run` builds in release mode and starts the selected binaries in their app directories.
- On macOS, prefer Herd for local web development. Do not run `just dev` for the same app at the same time.

## Herd

Herd is optional and macOS-only. Domains come from the blueprints.

```sh
just herd-setup
just herd-setup moox
just herd-setup datio
just herd-status
```

`herd-setup` generates the selected apps, then runs `herd link` and `herd secure` from each app directory. The generated `herd.yml` uses the blueprint domain, for example:

```yaml
name: moox
secured: true
app_server:
  env:
    SERVER_HOST: "127.0.0.1"
    SERVER_PORT: "{{port}}"
    APP_URL: "https://moox.test"
```

Herd replaces `{{port}}` and serves the `.test` domain. Linux keeps `just dev`.

## Self-evolving architecture

```text
Developer / Moox AI
         │
         ▼
       xtask
         │
         ├── build    → isolated release candidate
         ├── validate → quality gates + candidate smoke test
         └── deploy   → independent job → live app
```

```sh
just build moox
just validate moox
just deploy moox
```

No tag, package publication or commit is required. The source fingerprint includes tracked and non-ignored untracked files. Generated apps, `Cargo.lock`, runtime secrets, databases and caches stay out of Git. Git submodules and symlinked source entries are unsupported.

| Stage | Responsibility |
| --- | --- |
| Build | Build frontends, compile the app, stage the candidate, record source and release fingerprints, invalidate previous validation |
| Validate | Require an unchanged source fingerprint, run fmt, release Clippy and tests for the app, its local crates and xtask, run declared package typecheck/lint/test scripts, boot the candidate, record validation |
| Deploy | Require a matching validation receipt, queue a launchd or systemd user job, recheck the fingerprint, swap `live/`, wait for readiness |

A validated candidate can be deployed after the mutable source tree has moved on. Do not edit sources during build or validation. This is a local consistency check, not a hermetic build or a security boundary.

```text
apps/moox/
├── Cargo.toml
├── src/
├── herd.yml
├── build/
│   ├── candidate/
│   ├── candidate.json
│   └── validated.json
├── live/
├── rollback/
├── data/
├── .runtime/
└── runtime.env
```

### Validation and readiness

xtask starts the candidate with `--moox-validate`, a 60-second timeout, a cleared environment, `MOOX_MODE=validation`, `MOOX_RELEASE_DIR` and a disposable `MOOX_DATA_DIR`. The app-side contract lives in [`crates/moox-runtime/README.md`](crates/moox-runtime/README.md).

Live readiness is a separate gate. xtask waits up to 45 seconds for a marker that matches the current managed PID and stays stable for two seconds.

### Deploy

Self-deployment uses launchd on macOS and systemd user services on Linux. Windows self-deployment is not supported. The app folder, Cargo package and binary name must match. Services run as the repository owner. This deploy path is monorepo `xtask`. An installed platform keeps its queue worker and scheduler alive without `xtask`; see [`moox-jobs`](crates/moox-jobs/README.md) and [`moox-schedule`](crates/moox-schedule/README.md).

On macOS, run from a logged-in GUI session. xtask writes `.xtask/launchd/com.moox.app.<app>.plist` and a one-shot deploy agent. Inspect with:

```sh
cat .xtask/deploy-moox.json
launchctl print "gui/$(id -u)/com.moox.app.moox"
tail -n 100 .xtask/deploy-moox.log
```

On Linux, install `xtask/systemd/moox-app@.service` after replacing `/ABSOLUTE/PATH/moox`, then `systemctl --user daemon-reload`.

Deployment is asynchronous. A successful CLI exit means the job was accepted. Stop `just dev` or `just run` for the same target first. Suite deploys promote apps independently.

The previous release stays in `live/` through build and validation. The worker then moves it to `rollback/`, starts the candidate and restores the old release if readiness fails. There is a short cutover interruption. Leftover `rollback/` blocks the next deploy until it is inspected. Database migrations stay manual; both releases must support the current schema during cutover.

`xtask/integration/fixture/` is a disposable deploy drill. Copy it to `apps/deploy-fixture` only for that exercise, then remove it and regenerate the lockfile.

## Cleanup

Stop development processes first. `just clean` removes app build directories, package `dist/` directories and crate dist directories, then runs `cargo clean`. Persistent data, live releases, rollback directories and the deployment journal stay in place.
