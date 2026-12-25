---
id: abov8
title: Stage crates.io dumps and partition download history
type: bug
status: done
priority: 2
scope: [datio/datio-source-crates-io]
affects: []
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

## Verification

PostgreSQL 18: migrated a populated fixture and exercised cutover with
100,000 rows. PostgreSQL reported a single index build and inferred the
partition bound from the existing check. The crate tests cover concurrent
reads, repeat imports, rollback, the partial first month and cursor retention.
Production-scale timing and the live database migration remain untested.
