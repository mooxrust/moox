---
id: ogt6s
title: Retire the previous Worker app
type: task
status: active
priority: 2
scope: [datio/datio-worker]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee: alf_cursor_datio-worker_close-ogt6s
github:
---

# Retire the previous Worker app

## Description

`worker.test` still serves the previous Worker app, and its launchd, systemd and Docker process files still exist. The generated `datio-worker` app already runs the live queue worker and scheduler.

## Done when

- `worker.test` is served by `datio-worker`.
- The process files of the previous app are removed, so no second worker can start.
