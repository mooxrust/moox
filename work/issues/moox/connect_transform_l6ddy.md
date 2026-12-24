---
id: l6ddy
title: Define the component boundaries for Moox Connect and Transform
type: task
status: done
priority: 6
scope: [moox/moox-connect, moox/moox-transform]
affects: [repo/docs]
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Define the component boundaries for Moox Connect and Transform

## Description

Parametrizable fetch and transform jobs are not in a worker core. Moox PHP splits this into [`moox/connect`](https://github.com/mooxphp/moox/), which fetches API data, and [`moox/transform`](https://github.com/mooxphp/moox/), which maps records. The Rust equivalents do not exist, so every Datio source crate holds its own jobs, clients and schema.

## Decision

The maintainer approved two independent [components](../../scopes.md) following Moox PHP. Connect retrieves API data. Transform maps records independently of how they were retrieved. Keeping these responsibilities separate allows other sources to reuse Transform without depending on an API client. Combining them in the worker core would couple both operations to worker execution.

The Rust implementation and any migration of Datio jobs remain future work.

## Done when

- A maintainer approves the scopes and design.
