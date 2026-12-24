---
id: y2q33
title: Add continuous integration
type: task
status: open
priority: 2
scope: [repo/*]
affects: []
milestone:
plan: repo/docs_work-structure
parent:
blocked_by: []
assignee:
github:
---

# Add continuous integration

## Description

There is no CI. Nothing checks a pull request automatically. The commands exist: `just work-check`, `just check`, `just test` and `just lint`. Some of them need generated apps, the Laravel CLI and PostgreSQL. Amp's orb setup describes one development environment; CI must provision its own appropriate environment. The [existing lint issue](rust_lint-green_g9vfk.md) tracks a failing baseline on `main`; failures must not be hidden. CI provides evidence in the [PR review workflow](../../README.md#pull-request-review), not human approval.

## Done when

- Every pull request runs the checks.
- Every applicable check reports its actual outcome on the pull request; any skipped or unavailable check is visible with its reason.
- A failed check is visible on the pull request and is not reported as passing.
- Include `just scope` once that separate capability is implemented.
- The PR review template and machine-readable release-impact field remain distinct from CI results and native human approvals.
