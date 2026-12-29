---
id: uybyf
title: Speed up the Go and npm imports and keep their initialization finished
type: task
status: active
priority: 2
scope:
- datio/datio-source-go
- datio/datio-source-npm
affects:
- datio/datio-worker
parent: null
blocked_by: []
assignee: alf_claude_datio_faster-go-npm
github: null
---

# Speed up the Go and npm imports and keep their initialization finished

## Description

Measured on the live worker on 2026-12-29. FetchManifests reads the whole Go versions table (68 million rows, about 23 of 30 seconds per run) to choose 320 versions, because no index matches its order. The remaining 63 million versions would take about 131 days. Both sources build an HTTP client per item, so no connection is reused. npm runs use 16 of 60 seconds. One changed package or one new module sets a finished source back to initializing, although sync_state.finalized_at exists for this and is never written. The maintainer asked directly for these fixes. GitHub is not part of this issue.

## Done when

- FetchManifests chooses its versions through a matching partial index, tagged versions before pseudo-versions.
- Go and npm jobs share one HTTP client per run.
- A completed initialization is recorded once in finalized_at, and later changes no longer return the source to initializing.
- The default pace of both sources is raised and documented.
- Tests cover the version order and the recorded initialization.
