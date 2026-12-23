# Moox Blueprints

A blueprint is the tracked plan for one generated application. `laravel new --rust` supplies the current Laravel Rust skeleton. The blueprint then sets the app identity, environment, domain and package composition.

Each blueprint contains:

| File | Purpose |
| --- | --- |
| `Cargo.toml` | Package name and app-specific crate dependencies. The generator keeps the `laravel-rust` version from the fresh skeleton and merges these dependencies into the generated manifest. |
| `env.example` | App name, URL, database and any other defaults that differ from the Laravel skeleton. |
| `README.md` | What this app is for. |
| `app.rs` | Application bootstrap copied to `src/app.rs`. Laravel Rust does not auto-register package service providers, so this file is the explicit composition root. |

`lib.rs` stays with the Laravel skeleton. `xtask` writes `src/main.rs` so every app implements `--moox-validate`, readiness and `APP_BASE_PATH` through `moox-runtime`.

A TOML-only composition file could generate `app.rs` later. Until crates exist, an explicit `app.rs` is the smaller and clearer contract.

Herd domain, Vite host and `herd.yml` are derived from `APP_URL` in `env.example`. `https://moox.test` becomes site `moox`. `https://api.datio.test` becomes site `api.datio`.

## Available blueprints

| App | Domain | Port |
| --- | --- | ---: |
| moox | `moox.test` | 8100 |
| laraverse | `laraverse.test` | 8101 |
| datio-central | `central.datio.test` | 8102 |
| datio-api | `api.datio.test` | 8103 |
| datio-web | `datio.test` | 8104 |
| datio-worker | `worker.datio.test` | 8105 |
| alf-mx | `alf-mx.test` | 8106 |
| moox-test | `moox-test.test` | 8107 |
