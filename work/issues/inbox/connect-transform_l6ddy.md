---
id: l6ddy
title: Port Moox Connect and Transform to Rust
type: feature
status: open
priority: 6
scope: []
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Port Moox Connect and Transform to Rust

## Description

Parametrizable fetch and transform jobs are not in a worker core. Moox PHP splits this into [`moox/connect`](https://github.com/mooxphp/moox/), which fetches API data, and [`moox/transform`](https://github.com/mooxphp/moox/), which maps records. The Rust equivalents do not exist, so every Datio source crate holds its own jobs, clients and schema.

There is no scope for it yet. It needs a plan before code.

## Done when

- Scopes are approved and a plan is accepted.
