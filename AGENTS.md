# Moox Rust

Read [`README.md`](README.md) first. Nested contracts:

- [`apps/README.md`](apps/README.md)
- [`blueprints/README.md`](blueprints/README.md)
- [`crates/README.md`](crates/README.md)
- [`packages/README.md`](packages/README.md)
- [`crates/moox-runtime/README.md`](crates/moox-runtime/README.md)
- [`crates/moox-jobs/README.md`](crates/moox-jobs/README.md)
- [`crates/moox-schedule/README.md`](crates/moox-schedule/README.md)
- [`STATUS.md`](STATUS.md)

## Source of truth

Edit tracked sources only:

- `blueprints/<app>/` for generated app identity, `app.rs`, env and crate dependencies
- `crates/` for shared Rust
- `packages/` for frontend sources
- `xtask/`, `justfile` and root workspace files for tooling

`apps/` is generated. Follow [`apps/README.md`](apps/README.md). After a blueprint or crate change, run `just generate <app>`.

`herd.yml` is generated from the blueprint `APP_URL`. Do not commit it.

`Cargo.lock` is local. `pnpm-lock.yaml` is committed.

## Commands

Use `just` from the repository root. The command index and target rules are in the [root README](README.md#commands).

## App and crate rules

- Generated apps start through `moox_runtime::run(app::configure)`.
- Put composition in blueprint `app.rs`. Laravel Rust does not auto-register crate providers.
- Name UI packages in `[package.metadata.moox]` as described in [`crates/README.md`](crates/README.md).
- Keep frontend sources in `packages/<name>`, not inside crates.
- Keep app routes and providers out of [`moox-runtime`](crates/moox-runtime/README.md).
- [`moox-test`](crates/moox-test/README.md) is the current fullstack reference.

When working inside a generated Laravel app, follow that app's `AGENTS.md` and the version-matched Laravel Rust docs. Change the blueprint if the generated file would be overwritten.

## Status

[`STATUS.md`](STATUS.md) is the tracked gap list. It exists beside the documentation and must be kept in shape the same way: read it before planning work, and update it in the same change that closes or opens a gap. Do not leave gaps only in chat, a canvas or a local note.

## Do not

- Commit generated apps, `herd.yml`, `Cargo.lock`, `.env`, `live/`, `data/` or build output
- Edit `apps/<app>/src` as the lasting fix
- Document a second architecture beside `README.md`
- Leave [`STATUS.md`](STATUS.md) stale
