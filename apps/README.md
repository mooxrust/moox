# Moox Apps

This directory is generated and gitignored. Only this README is tracked.

Blueprints in [`/blueprints`](../blueprints/README.md) describe each app. `xtask` creates the Laravel Rust skeleton, applies the blueprint including the workspace `laravel-rust` pin, writes `herd.yml` from the blueprint `APP_URL`, and updates the tracked workspace lockfile only when every app is generated.

```sh
just generate
just generate <app>
just rebuild
just rebuild <app>
just build
just build <app>
```

`generate` creates missing apps and refreshes blueprint overlays. `rebuild` removes the generated skeleton and creates it again. `build` builds the selected frontends and compiles the app binaries in release mode. Without a target, each command uses `all`. Both generate and rebuild preserve `.env`, `data/` and `storage/`. An existing `.env` keeps its current values. Generate adds only keys from the blueprint `env.example` that are missing in `.env`. It also disables Laravel Rust Inertia and removes the Inertia files, middleware, npm packages and `INERTIA_*` keys of the skeleton. When a blueprint provides `src/testing.rs` or `tests/`, generate copies those files over the skeleton.

`build`, `dev` and `run` generate a missing app first. They do not refresh an existing one, and `dev` does not watch `blueprints/`. After a blueprint change, run `just generate <app>` before relying on the generated tree. The command index is in the [root README](../README.md#commands).

Each crate embeds its frontend bundle at compile time through `laravel::embed!("…/dist")`. The bundle is produced by `just build <app>` or `just dev <app>`: the frontend runs first, its `dist/` is copied into the owning crate, and the app binary is compiled against it. Running `laravel dev` inside a generated app (for example what Herd starts) only watches the app's own Rust sources, not `packages/` or `crates/<name>/*/dist`. Frontend edits reach the running app only after `just dev <app>` or a fresh `just build <app>`.

Cargo loads every workspace manifest before it can start `xtask`. If a removed crate blocks generation after a branch change, remove its obsolete dependency table from each affected `apps/<app>/Cargo.toml` and run `just generate` for all apps. Keep the app directories and their data in place.

Do not edit generated app trees as the source of truth. Change the blueprint or a crate, then generate again.
