---
id: g9vfk
title: Make just lint pass on main
type: bug
status: done
priority: 2
scope: [repo/rust]
affects: [datio/datio-core, moox/moox-jobs]
milestone:
plan:
parent:
blocked_by: []
assignee: alf_amp_repo_lint-green
github:
---

# Make just lint pass on main

## Description

`just lint` fails on `main` at `7467987`, checked in an Amp orb with Rust 1.101.0. `just check` and `just test` pass.

- `cargo fmt --all -- --check` reports unformatted code in `crates/datio-core`: `src/jobs.rs`, `src/sources.rs`, `src/store.rs` and `tests/package.rs`.
- `cargo clippy --workspace --all-targets -- -D warnings` fails with `collapsible_if` in `crates/datio-core/src/sources.rs:323` and `while_let_loop` in `crates/moox-jobs/src/failures.rs:292`.

`rust-toolchain.toml` pins the moving `stable` channel, so new Clippy lints can break `just lint` without a code change. Pinning a version would make the lint result reproducible, at the cost of manual upgrades.

Proposed classification: P2, because the quality gate cannot pass and future CI would fail from the start.

## Decision

On 2026-12-24 Alf (maintainer) decided to pin Rust: `rust-toolchain.toml` uses `channel = "1.101.0"`. Upgrades are deliberate changes that bump the version and keep `just lint` passing. Laravel Rust requires at least Rust 1.99.

## Done when

- `just lint` passes on `main`.
- A decision is recorded whether `rust-toolchain.toml` pins a Rust version.
