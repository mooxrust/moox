---
id: msbv9
title: Import the crates.io dump after its daily publication
type: bug
status: active
priority: 2
scope: [datio/datio-source-crates-io]
affects: []
parent:
blocked_by: []
assignee: alf_herd_datio_crates-dump-schedule
github:
---

# Import the crates.io dump after its daily publication

## Description

crates.io creates its database dump daily at 02:00 UTC and publishes it about
ten minutes later. The scheduler imports at midnight UTC, and the local worker
24 hours after its previous dispatch. Both usually fetch the previous day's dump,
so the catalog goes live about a day old and the catch-up must replay a full
day of changes through the rate-limited API (12,228 crates on 2026-12-25).
Direct maintainer request: import at 03:00 UTC.

## Done when

- The scheduler and the local worker dispatch the dump import daily at 03:00 UTC.
- A worker without a snapshot still imports immediately.
