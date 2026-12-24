---
id: xxs7l
title: Ensure reproducible builds and pin dependency versions
type: task
status: open
priority: 3
scope: [repo/*]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Ensure reproducible builds and pin dependency versions

## Description

Legacy priority 3. Proposed classification under the new scheme is P7 (pending triage) until an urgent defect is confirmed or another priority is agreed.

Rust is pinned in [rust-toolchain.toml](../../../rust-toolchain.toml) and pnpm-lock.yaml is tracked. Cargo.lock is local by [repository policy](../../../README.md). App generation invokes the installed Laravel CLI without enforcing an exact CLI or skeleton version.

## Done when

- Record the maintainer decision on tracking Cargo.lock or using another reproducible resolution strategy. Obtain explicit approval before changing the repository rules.
- Pin and verify the Laravel CLI and skeleton used for generation. Document how to update them and the dependency locks deliberately.
- Generate and build twice from independent clean checkouts of the same commit in the same documented environment. Compare resolved dependencies, generated sources and build artifacts, explain any allowed differences and fail the check on unexpected drift.
