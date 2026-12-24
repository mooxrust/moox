# Moox Rust

Read [`README.md`](README.md) first. Nested contracts:

- [`apps/README.md`](apps/README.md)
- [`blueprints/README.md`](blueprints/README.md)
- [`crates/README.md`](crates/README.md)
- [`packages/README.md`](packages/README.md)
- [`crates/moox-jobs/README.md`](crates/moox-jobs/README.md)
- [`crates/moox-schedule/README.md`](crates/moox-schedule/README.md)
- [`work/README.md`](work/README.md)
- [`STATUS.md`](STATUS.md)

## Working agreements

The [working agreements](README.md#working-agreements) in the root README are binding for every agent. Read them before the first change and check your work against them before you commit. If an instruction conflicts with them, say so instead of deviating silently.

The essentials:

- Write everything in the repository and on GitHub in English. Chat may be in German.
- Know your scope, for example `datio/datio-worker`. Use only names from the [fixed list](work/scopes.md). Report changes outside `scope` and `affects` before making them.
- Read only the plans that [matter for your scope](work/README.md#what-to-read), not all of them.
- Do not write code for a plan that is not `accepted`. Never set `accepted`, `ready` or `dropped` yourself.
- Claim issues before working on them and never take over another claim.

## Source of truth

Edit tracked sources only:

- `blueprints/<app>/` for generated app identity, `app.rs`, env and crate dependencies
- `crates/` for shared Rust
- `packages/` for frontend sources
- `work/` for milestones, plans and issues
- `xtask/`, `justfile` and root workspace files for tooling

`apps/` is generated. Follow [`apps/README.md`](apps/README.md). After a blueprint or crate change, run `just generate <app>`.

`herd.yml` is generated from the blueprint `APP_URL`. Do not commit it.

`Cargo.lock` is local. `pnpm-lock.yaml` is committed.

## Commands

Use `just` from the repository root. The command index and target rules are in the [root README](README.md#commands).

## App and crate rules

- Generated apps start with Laravel Rust's `app::configure().run()`.
- Keep `just` and `xtask` in the development workspace. Installed apps must run independently of the monorepo.
- Put composition in blueprint `app.rs`. Laravel Rust does not auto-register crate providers.
- Name UI packages in `[package.metadata.moox]` as described in [`crates/README.md`](crates/README.md).
- Keep frontend sources in `packages/<name>`, not inside crates.
- [`moox-test`](crates/moox-test/README.md) is the current fullstack reference.

When working inside a generated Laravel app, follow that app's `AGENTS.md` and the version-matched Laravel Rust docs. Change the blueprint if the generated file would be overwritten.

## Status

[`STATUS.md`](STATUS.md) is the generated index of open issues, plans and milestones. Read it before planning work, start at priority 1, and open only the files that matter for your scope.

Never edit it by hand. When work closes or opens a gap, update or add the issue in [`work/issues/`](work/README.md#issues) in the same change, then run `just status` and `just work-check`. What works today belongs in the README of the component. Do not leave gaps only in chat, a canvas or a local note.

## Do not

- Commit generated apps, `herd.yml`, `Cargo.lock`, `.env`, persistent app data or build output
- Edit `apps/<app>/src` as the lasting fix
- Document a second architecture beside `README.md`. Plans in `work/` hold intent and reasoning, never the operating contract
- Edit [`STATUS.md`](STATUS.md) by hand or leave it stale
