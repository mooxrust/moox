---
id: abov8
title: Stage crates.io dumps and partition download history
type: bug
status: active
priority: 2
scope: [datio/datio-source-crates-io]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee: alf_herd_datio_stage-crates-dump
github:
---

# Stage crates.io dumps and partition download history

## Description

The daily import blocks status collection and refresh jobs while replacing
the catalog and the rolling download window. Direct maintainer request.
Worker: alf_herd (local Herd, OpenCode, GPT-6.3 Astra, account adrolli).
Local repository, PostgreSQL and browser access.

## Done when

- Stage and validate the dump before a short atomic cutover.
- Replace download partitions while retaining older history and archive progress.
- Verify migration, repeat imports, concurrent reads and rollback in isolation.
