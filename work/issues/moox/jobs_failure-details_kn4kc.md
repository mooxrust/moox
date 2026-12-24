---
id: kn4kc
title: Make individual failures and their error text reachable
type: bug
status: active
priority: 1
scope: [moox/moox-jobs]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee: claude/project-thread-jbi3o8
github:
---

# Make individual failures and their error text reachable

## Description

Two gaps in `Failures` in `jobs.tsx`:

- In the default density, individual failures are not reachable. The grouped view offers only retry, without details or forget.
- In the Individual density, the failure detail shows the payload instead of the error text as soon as a payload is available.

`GET /api/jobs/failed` already accepts `group`, so a group can open its individual failures.

## Done when

- Every density leads from a failure group to its individual failures, with retry and forget.
- The detail shows the error text, and the payload in addition when the verbosity collects it.
