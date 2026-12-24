---
id: m7rh7
title: Degrade a source on repeated job failures instead of a single one
type: bug
status: done
priority: 3
scope: [datio/datio-core]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee: alf_opencode_datio-core_failure-threshold
github:
---

# Degrade a source on repeated job failures instead of a single one

## Description

`observe_queue` degraded a source on one failed job. On 2026-12-24 at 23:24:48
a single "Incomplete Packagist response" — a lagging mirror, the known
transient case — showed Packagist as degraded for 8 minutes 13 seconds while
250 of its jobs succeeded in the same window.

An earlier attempt to fix this compared the failure against `last_success_at`,
but that field means each source's own leading run, not "a job succeeded": for
Packagist it is `SyncChanges`, which runs every ten minutes. The
[core README](../../../crates/datio-core/README.md) promised "not yet followed
by a success" and the code could not deliver it.

Resolved by reading the two most recent failures of the queue instead of only
the latest, so the threshold needs no second table and `datio-core` keeps
depending on nothing but Laravel's `failed_jobs`. A source is degraded when
both failures lie within fifteen minutes and its leading run has not succeeded
since. The condition against `last_success_at` stays as the faster release: one
successful leading run clears the state immediately.

## Done when

- A single failed job no longer degrades a source.
- The condition holds without reading the queue implementation's own tables,
  so `datio-core` keeps working against Laravel's `failed_jobs` alone.
- The README describes what the code does, including what the threshold costs
  sources with few, large jobs.
