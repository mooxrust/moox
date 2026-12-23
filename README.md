# moox Rust

[moox PHP](https://github.com/mooxphp/moox/) is a Laravel PHP and Filament framework with nearly 100 packages. moox Rust is a greenfield reimplementation on Laravel Rust. It starts as an AI-driven software factory: humans and moox AI use the same `just` and `xtask` commands.

This README is the operating contract for the current repository. Nested READMEs describe `apps/`, `blueprints/`, `crates/` and `packages/`. Agents start with [`AGENTS.md`](AGENTS.md).

## Nomenclature

| Term | Description |
| --- | --- |
| moox | Brand for the ecosystem |
| Datio | Brand for static data and API services |
| Laraverse | Brand for Laravel package search |
| moox PHP | Laravel PHP based framework |
| moox Rust | Laravel Rust based framework |
| App | Generated, executable Rust application under `apps/` |
| Blueprint | Tracked plan for one generated app under `blueprints/` |
| Package | JavaScript / TypeScript package under `packages/` |
| Crate | Rust crate under `crates/` |
| Frontend | UI for website, admin or shell |
| Admin | Package for admin panels |
| Website | Package for website islands and assets |
| Shell | Host package that loads admin frontends |
| Suite | Apps that share a hyphen prefix, for example `datio-*` |
| Resource | Migration, model, table, form and blocks |
| Block | Editor block with a website representation |
| Theme | Website templates, styles and assets |

## Current state

The repository already contains the monorepo tooling, generated-app workflow, runtime contract and a first fullstack slice:

- `xtask` generates apps, builds candidates, validates and deploys
- `moox-runtime` implements `--moox-validate`, readiness and `APP_BASE_PATH`
- `moox-test` is the throwaway fullstack run: crate REST API, MiniJinja page, React package

The product crates and hosts from the original concept are still ahead: `moox-core`, `moox-ai`, `moox-hub`, a Vite composition host, MiniJinja website cache and prewarming, SSE, and the moox AI harness. Generated apps other than `moox-test` are Laravel Rust skeletons until those crates exist.

## Conventions

moox crates follow:

> API First. Headless by Design. Fullstack by Default.

Public websites follow:

> HTML First. Progressive Enhancement. Islands where needed.

Admin and AI use React, TanStack, Vite, REST and SSE. Websites use MiniJinja, server-rendered HTML, a static file cache, on-demand rendering and automatic prewarming, with optional interactive islands. The progressive-enhancement library and website asset toolchain remain open.

## Repository

```text
mooxrust/
├── AGENTS.md
├── CLAUDE.md
├── README.md
├── Cargo.toml
├── justfile
├── package.json
├── pnpm-workspace.yaml
├── pnpm-lock.yaml
├── rust-toolchain.toml
├── xtask/
├── blueprints/
│   └── <app>/
│       ├── Cargo.toml
│       ├── app.rs
│       ├── env.example
│       └── README.md
├── crates/
│   ├── moox-runtime/
│   └── moox-test/
├── packages/
│   └── moox-test/
└── apps/                 # generated, gitignored except README.md
```

Tracked sources of truth are blueprints, crates, packages, `xtask` and the root tooling files. `apps/` is generated. `Cargo.lock` is local and gitignored. `pnpm-lock.yaml` is committed.

`herd.yml` is generated into each app from the blueprint `APP_URL`. It is not stored in Git.

## Applications

| App | Domain | Port | Database |
| --- | --- | ---: | --- |
| moox | `moox.test` | 8100 | `moox` |
| laraverse | `laraverse.test` | 8101 | `laraverse` |
| datio-central | `central.datio.test` | 8102 | `datio_central` |
| datio-api | `api.datio.test` | 8103 | `datio_api` |
| datio-web | `datio.test` | 8104 | `datio_web` |
| datio-worker | `worker.datio.test` | 8105 | `datio_worker` |
| alf-mx | `alf-mx.test` | 8106 | `alf_mx` |
| moox-test | `moox-test.test` | 8107 | `moox_test` |

Each generated app is a Cargo binary package. Its package name is its CLI target. A multi-binary app must declare `default-run`. Selected apps must have distinct executable names.

An exact app name takes precedence over a suite. Otherwise a suite selects names with the matching hyphen prefix, for example `datio` selects `datio-*`. Unknown targets fail.

## Tooling

| Tool | Managed by | Purpose |
| --- | --- | --- |
| xtask | Cargo workspace | Generate, build, develop, validate, deploy |
| Vite | pnpm | Frontend bundling and HMR |
| TypeScript | pnpm | Type checking |
| MiniJinja | Cargo | Website template rendering |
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

On a fresh checkout `apps/` contains only `apps/README.md`. `just setup` writes a local `Cargo.lock`, generates every missing app from its blueprint with the current Laravel Rust skeleton, and runs `pnpm install`. Generate needs the Laravel CLI, a running PostgreSQL server and `psql`.

Useful follow-ups:

```bash
just generate
just generate moox
just rebuild moox
just build moox-test
just validate moox-test
```

`generate` creates missing apps and refreshes blueprint overlays. `rebuild` recreates the Laravel skeleton and keeps durable runtime files such as `.env`, `data/`, `live/`, `storage/` and `.runtime/`. `build`, `validate`, `dev` and `run` generate a missing app first. After a blueprint change, run `just generate <app>` before relying on the generated tree.

Do not edit generated app trees as the source of truth. Change the blueprint or a crate, then generate again.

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
| `just update` | Update Cargo and pnpm dependencies |
| `just clean` | Remove build artifacts |
| `just clean-cache` | Remove website HTML caches |
| `just clean-all` | Also remove package `node_modules` |
| `just tree [app]` | Show a Cargo dependency tree |
| `just metadata` | Show Cargo workspace metadata |
| `just herd-setup [target]` | Register generated apps with Herd on macOS |
| `just herd-status` | Show Herd sites, certificates and processes |

`just check`, `just test` and `just lint` cover the Cargo workspace and the pnpm packages under `packages/*`. Generated Laravel apps keep their own npm frontend until a composition host replaces that skeleton.

## Blueprints

A blueprint is the tracked plan for one app. `laravel new --rust` supplies the skeleton. The blueprint then sets identity, environment, domain and crate composition.

| File | Purpose |
| --- | --- |
| `Cargo.toml` | Package name and app-specific dependencies. The generator keeps the skeleton `laravel-rust` version and injects `moox-runtime`. |
| `env.example` | App name, `APP_URL`, port, database and other defaults |
| `app.rs` | Composition root copied to `src/app.rs` |
| `README.md` | What the app is for |

`xtask` writes `src/main.rs` so every app starts through `moox-runtime`. Domain, Vite host and `herd.yml` come from `APP_URL` in `env.example`. See [`blueprints/README.md`](blueprints/README.md).

## Crates and packages

Shared Rust crates live in `crates/` and stay in Git. Frontend sources live in flat packages: `packages/<name>`.

```toml
[package.metadata.moox]
rest = true
admin = "moox-core-admin"
website = "moox-core-website"
shell = "moox-webshell"
```

Unknown or missing keys are disabled. `rest` is a boolean. `admin`, `website` and `shell` name packages in `/packages`. Each named package needs `package.json` and a `build` script. `xtask` builds those packages and copies `dist/` to `crates/<crate>/admin/dist`, `website/dist` or `shell/dist`.

`moox-test` currently uses `admin = "moox-test"`. `moox-runtime` is the shared process entry and is not a UI module.

A Vite composition host, automatic REST registration and a shared website template engine are not implemented yet. `moox-test` registers its provider in the blueprint `app.rs` and serves its own package. See [`crates/README.md`](crates/README.md) and [`packages/README.md`](packages/README.md).

## Build

`build` resolves the selected apps with Cargo metadata, follows local crate dependencies, builds the enabled frontend packages, then compiles each binary. A successful release build stages the executable and runtime files in `apps/<app>/build/candidate/`. The live release is never built in place.

xtask writes `modules.json` into the build output and sets:

| Variable | Meaning |
| --- | --- |
| `MOOX_APP` | Selected application Cargo package name |
| `MOOX_MODULES_FILE` | Absolute path to the generated module manifest |
| `MOOX_BUILD_DIR` | App-specific generated output directory |
| `MOOX_RELEASE_DIR` | Candidate or live release directory at runtime |
| `MOOX_DATA_DIR` | Persistent app data, or disposable validation data |
| `MOOX_MODE` | `production` or `validation` where applicable |
| `MOOX_WORKSPACE_DIR` | Repository root for later moox AI build commands |
| `MOOX_READY_FILE` | Production readiness marker |
| `MOOX_RUNTIME_ENV_FILE` | Optional production `runtime.env` outside the release |

xtask stages `public/`, `resources/`, `lang/`, `database/` and `storage/` into the candidate. Generated apps read runtime files from `APP_BASE_PATH`, which deploy sets to the live release directory.

Cargo metadata is the workspace feature graph, not the exact per-invocation compile graph. Optional features unified through another workspace member can select extra modules. The current contract is the local-path monorepo.

## Dev and run

- `just dev` compiles the chosen apps and starts temporary copies of their binaries so Cargo can replace the originals.
- `notify` watches app and crate sources plus website templates. Blueprint changes are applied by `just generate`, not by the watcher.
- Package `dev` scripts run through pnpm. Generated Laravel apps still carry their own Vite process for the skeleton frontend.
- A failed compile leaves the running backends in place. Concurrent xtask sessions for the same app are unsupported.
- `just run` builds in release mode and starts the selected binaries in their app directories.
- On macOS, prefer Herd for local web development. Do not run `just dev` for the same app at the same time.

## Herd

Herd is optional and macOS-only. After apps exist:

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
Developer / moox AI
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

### Validation

Each executable must implement `--moox-validate`:

1. Boot in validation mode with disposable data and no production credentials.
2. Check startup and the resources the app needs.
3. Print exactly `MOOX_VALIDATION_OK` on its own line after success, then exit 0.

xtask starts the candidate with a 60-second timeout, a cleared environment, `MOOX_MODE=validation`, `MOOX_RELEASE_DIR` and a disposable `MOOX_DATA_DIR`. Generated Laravel apps implement this in `moox-runtime`: they boot against the candidate, check `public/` and `resources/views`, then print `MOOX_VALIDATION_OK`. Broader smoke tests belong in the crates as they appear.

### Readiness

The candidate smoke test and live readiness are separate gates. The live app:

- runs in the foreground
- uses `MOOX_RELEASE_DIR` and `MOOX_DATA_DIR`
- loads `runtime.env` only in production
- writes its PID to `MOOX_READY_FILE` after boot
- handles normal shutdown signals

Generated apps call the readiness helper from `moox-runtime` after boot. xtask waits up to 45 seconds for a marker that matches the current managed PID and stays stable for two seconds.

### Deploy

Self-deployment uses launchd on macOS and systemd user services on Linux. Windows self-deployment is not supported. The app folder, Cargo package and binary name must match. Services run as the repository owner.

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

## Not yet implemented

- Product crates `moox-core`, `moox-ai` and `moox-hub`
- Shared admin shell and Vite composition host
- Automatic module and REST registration
- MiniJinja website cache, prewarming and islands
- SSE
- moox AI harness
- Per-app feature or platform-specific composition
- Windows self-deployment

Until those exist, `moox-test` is the reference for crate metadata, package build, REST and runtime contracts.
