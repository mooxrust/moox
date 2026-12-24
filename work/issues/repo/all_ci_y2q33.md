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

There is no CI. Nothing checks a pull request automatically. The commands exist: `just work-check`, `just check`, `just test` and `just lint`. Some of them need generated apps, the Laravel CLI and PostgreSQL.

## Done when

- Every pull request runs the checks.
- A failed check is visible on the pull request.
