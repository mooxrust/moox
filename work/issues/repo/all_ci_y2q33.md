---
id: y2q33
title: Add continuous integration
type: task
status: done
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

The [pull request workflow](../../../.github/workflows/ci.yml) runs the four repository checks with generated apps and disposable services. The [scope check](xtask_scope-check_f7flg.md) will join them when its command exists. GitHub-hosted execution still needs verification on the first pull request.

## Done when

- Every pull request runs the checks.
- Every applicable check reports its actual outcome on the pull request; any skipped or unavailable check is visible with its reason.
- A failed check is visible on the pull request and is not reported as passing.
- Report validation failures for missing issue references and dependency cycles through `just work-check`.
- Include [`just scope`](xtask_scope-check_f7flg.md) once that separate capability is implemented.
- The PR review template and machine-readable release-impact field remain distinct from CI results and native human approvals.
