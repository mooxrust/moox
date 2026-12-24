---
id: oal06
title: Check the four sources against their READMEs in live operation
type: task
status: done
priority: 3
scope: [datio/datio-source-*]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Check the four sources against their READMEs in live operation

## Description

The READMEs of the four source crates describe more than the running jobs are known to do. Compare jobs, limits and modes with live operation.

Checked against the running code on 2026-12-24. Four differences were found and
closed in the same change: Packagist's `DeriveDependents` was never registered
in the production scheduler, Go deleted an indexed version instead of recording
`manifest_status='unavailable'`, the Go proxy client had no backoff on 429 and
5xx, and npm read last week where the README promised the previous day. Each
fix has a regression test, and every source was verified live afterwards.

What the live run additionally surfaced is recorded with the sources: the pace
of npm and Go, which was far below what the registries allow, and the two
signal errors behind the dashboard problems (a single failed job degrading a
source that had succeeded since, and Packagist jobs killed by a timeout below
their own client's retry budget).

## Done when

- Every README matches the running jobs.
- Remaining differences are recorded as issues.
