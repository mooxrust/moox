---
id: ogt6s
title: Retire the previous Worker app
type: task
status: done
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

The previous Worker app has been deleted. The live platform is `datio-worker` at `worker.datio.test`. That domain is intentional.

The previous app's process files are gone, so it cannot start a second queue worker. The launchd agents `com.moox.jobs.datio-worker` and `com.moox.schedule.datio-worker` belong to `datio-worker` and stay in place.

## Done when

- The previous Worker app is removed.
- `datio-worker` remains the live platform at `worker.datio.test`.
- The process files of the previous app are removed, so no second worker can start.
