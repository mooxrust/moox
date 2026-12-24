---
id: l6ddy
title: Port Moox Connect and Transform to Rust
type: feature
status: active
priority: 6
scope: [repo/docs]
affects: []
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Port Moox Connect and Transform to Rust

## Description

Parametrizable fetch and transform jobs are not in a worker core. Moox PHP splits this into [`moox/connect`](https://github.com/mooxphp/moox/), which fetches API data, and [`moox/transform`](https://github.com/mooxphp/moox/), which maps records. The Rust equivalents do not exist, so every Datio source crate holds its own jobs, clients and schema.

There is no scope for it yet. Document the architecture and alternatives here before implementation.

## Done when

- A maintainer approves the scopes and design.
