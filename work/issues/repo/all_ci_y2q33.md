---
id: y2q33
title: Add continuous integration
type: task
status: active
priority: 2
scope: [repo/*]
affects: []
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Add continuous integration

## Description

There is no CI. Nothing checks a pull request automatically. The commands exist: `just work-check`, `just check`, `just test` and `just lint`. Some of them need generated apps, the Laravel CLI and PostgreSQL. Amp's orb setup describes one development environment; CI must provision its own appropriate environment. The [lint baseline](https://github.com/mooxrust/moox/blob/8f7e38a9226fb8aff32b710a02931f869401dac9/work/issues/repo/rust_lint-green_g9vfk.md) was restored on `main`. CI must report regressions. CI provides evidence in the [PR review workflow](../../README.md#pull-request-review), not human approval.

## Done when

- Every pull request runs the checks.
- Every applicable check reports its actual outcome on the pull request; any skipped or unavailable check is visible with its reason.
- A failed check is visible on the pull request and is not reported as passing.
- Report validation failures for missing issue references and dependency cycles through `just work-check`.
- Include [`just scope`](xtask_scope-check_f7flg.md) once that separate capability is implemented.
- The PR review template and machine-readable release-impact field remain distinct from CI results and native human approvals.
