---
id: xxs7l
title: Ensure reproducible builds and pin dependency versions
type: task
status: open
priority: 4
scope: [repo/*]
affects: []
parent:
blocked_by: []
assignee:
github:
---

# Ensure reproducible builds and pin dependency versions

## Description

Rust is pinned in [rust-toolchain.toml](../../../rust-toolchain.toml). `pnpm-lock.yaml` and `Cargo.lock` are tracked. The maintainer decided in the [admin API contract review](https://github.com/mooxrust/moox/pull/31) to track `Cargo.lock`. [yw50o](all_upgrade-to-laravel-rust-0-7-and-pin-main-dependencies_yw50o.md) pins `laravel-rust` at `=0.7.0` and adds `just deps`. Generate adds missing lockfile entries and does not re-resolve existing versions. App generation still invokes the installed Laravel CLI without enforcing an exact skeleton archive. The current CLI is 0.5.5; generate applies the workspace `laravel-rust` pin after the skeleton is created.

## Done when

- Cargo.lock is tracked. This decision is recorded.
- Pin and verify the Laravel CLI and skeleton used for generation. Document how to update them and the dependency locks deliberately.
- Generate and build twice from independent clean checkouts of the same commit in the same documented environment. Compare resolved dependencies, generated sources and build artifacts, explain any allowed differences and fail the check on unexpected drift.
