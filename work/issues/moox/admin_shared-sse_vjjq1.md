---
id: vjjq1
title: Provide a shared SSE layer for admin packages
type: feature
status: open
priority: 4
scope: [moox/moox-admin]
affects: [moox/moox-jobs]
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Provide a shared SSE layer for admin packages

## Description

Jobs uses SSE at `/api/jobs/stream` with its own connection, watchdog and polling fallback. The rest of the admin stack has no shared layer, so the next package would build the same again.

## Done when

- Packages receive live updates through one shared layer, including the polling fallback.
- Jobs uses it.
