---
id: d3d4f
title: Define test coverage targets and quality gates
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

# Define test coverage targets and quality gates

## Description

The [pull request CI](../../../README.md#pull-request-ci) runs the Rust checks and the lint, test and typecheck scripts of all [frontend packages](../../../packages/README.md). It does not define what coverage to measure or which results should block a merge. Start with moox-schedule and datio-source-go, where test counts alone tell us little about the behavior covered.

## Done when

- Record a reproducible baseline for Rust and frontend packages, distinguishing unmeasured code from zero coverage and explaining exclusions.
- Identify critical untested behavior and link follow-up issues for the gaps.
- Document the agreed targets, which checks block a merge, how regressions are detected and how exceptions are reviewed. Show how a passing, failing or unavailable result appears on a PR.
