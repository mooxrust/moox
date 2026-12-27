# Moox Blueprints

A blueprint is the tracked plan for one generated application. `laravel new --rust` supplies the current Laravel Rust skeleton. The blueprint then sets the app identity, environment, domain and package composition.

Each blueprint contains:

| File | Purpose |
| --- | --- |
| `Cargo.toml` | Package name, license, workspace `laravel-rust` pin and app-specific crate dependencies. Generate applies the blueprint `laravel-rust` requirement and local path dependencies. |
| `env.example` | App name, URL, database and any other defaults that differ from the Laravel skeleton. Generate copies it to `.env` only when that file is missing. An existing `.env` keeps its values. |
| `README.md` | What this app is for. |
| `app.rs` | Application bootstrap copied to `src/app.rs`. Laravel Rust does not auto-register package service providers, so this file is the explicit composition root. |
| `database/seeders/` | Optional. Generate copies this directory over the skeleton seeders. |
| `src/testing.rs` | Optional. Generate copies this file over the skeleton test bootstrap after Inertia is removed. |
| `tests/` | Optional. Generate copies this directory over the skeleton tests. |

`lib.rs` and `LICENSE.md` stay with the Laravel skeleton. Generate writes `src/main.rs` with the native Laravel Rust entry point `app::configure().run()`.

A TOML-only composition file could generate `app.rs` later. Until crates exist, an explicit `app.rs` is the smaller and clearer contract.

Herd domain, Vite host and `herd.yml` are derived from `APP_URL` in `env.example`. `https://moox.test` becomes site `moox`. `https://api.datio.test` becomes site `api.datio`. Generate writes that file into the app; see [`apps/README.md`](../apps/README.md).

## Available blueprints

| App | Domain | Port | Database |
| --- | --- | ---: | --- |
| [moox](moox/README.md) | `moox.test` | 8100 | `moox` |
| [laraverse](laraverse/README.md) | `laraverse.test` | 8101 | `laraverse` |
| [datio-central](datio-central/README.md) | `central.datio.test` | 8102 | `datio_central` |
| [datio-api](datio-api/README.md) | `api.datio.test` | 8103 | `datio_api` |
| [datio-web](datio-web/README.md) | `datio.test` | 8104 | `datio_web` |
| [datio-worker](datio-worker/README.md) | `worker.datio.test` | 8105 | `datio_worker` |
| [alf-mx](alf-mx/README.md) | `alf-mx.test` | 8106 | `alf_mx` |
| [moox-test](moox-test/README.md) | `moox-test.test` | 8107 | `moox_test` |
| [moox-central](moox-central/README.md) | `moox-central.test` | 8108 | `moox_central` |
| [moox-cloud](moox-cloud/README.md) | `moox-cloud.test` | 8109 | `moox_cloud` |
| [moox-build](moox-build/README.md) | `moox-build.test` | 8110 | `moox_build` |
| [moox-devops](moox-devops/README.md) | `moox-devops.test` | 8111 | `moox_devops` |

Each generated app is a Cargo binary package. Its package name is its CLI target. Target selection is described in the [root README](../README.md#commands).
