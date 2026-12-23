# moox Rust

Read [`README.md`](README.md) first. Nested contracts live in [`apps/README.md`](apps/README.md), [`blueprints/README.md`](blueprints/README.md), [`crates/README.md`](crates/README.md) and [`packages/README.md`](packages/README.md).

## Source of truth

Edit tracked sources only:

- `blueprints/<app>/` for generated app identity, `app.rs`, env and crate dependencies
- `crates/` for shared Rust
- `packages/` for frontend sources
- `xtask/`, `justfile` and root workspace files for tooling

`apps/` is generated and gitignored except `apps/README.md`. Do not treat generated app trees as source. After a blueprint or crate change, run `just generate <app>`.

`herd.yml` is generated from the blueprint `APP_URL`. Do not commit it.

`Cargo.lock` is local. `pnpm-lock.yaml` is committed.

## Commands

```sh
just setup
just generate <app>
just rebuild <app>
just build <app>
just validate <app>
just deploy <app>
just herd-setup <app>
just verify
```

Use `just` from the repository root. Exact app names beat suite prefixes such as `datio`.

## App and crate rules

- Generated apps start through `moox_runtime::run(app::configure)`.
- Put composition in blueprint `app.rs`. Laravel Rust does not auto-register crate providers.
- Name UI packages in `[package.metadata.moox]` with package names, not booleans.
- Keep frontend sources in `packages/<name>`, not inside crates.
- `moox-runtime` owns validate, readiness, `runtime.env` and `APP_BASE_PATH`. Keep app routes and providers out of it.
- `moox-test` is the current fullstack reference.

When working inside a generated Laravel app, follow that app's `AGENTS.md` and the version-matched Laravel Rust docs. Change the blueprint if the generated file would be overwritten.

## Current gaps

These are not implemented yet: `moox-core`, `moox-ai`, `moox-hub`, admin shell, Vite composition host, automatic REST registration, website cache and prewarming, SSE, moox AI harness.

`just build` creates a missing app. It does not refresh an existing app after a blueprint edit. Run `just generate` for that.

Validation currently boots the candidate and checks `public/` and `resources/views`. Add crate-level smoke tests as product crates appear.

## Do not

- Commit generated apps, `herd.yml`, `Cargo.lock`, `.env`, `live/`, `data/` or build output
- Edit `apps/<app>/src` as the lasting fix
- Document a second architecture beside `README.md`
