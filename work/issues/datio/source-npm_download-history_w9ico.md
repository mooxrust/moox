---
id: w9ico
title: Store the npm download history back to 2015
type: feature
status: open
priority: 5
scope: [datio/datio-source-npm]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Store the npm download history back to 2015

## Description

Daily npm downloads reach back to 2015-01-10 but are not stored yet. Current weekly totals use the bulk endpoint. Limits and endpoints are in the [source README](../../../crates/datio-source-npm/README.md).

Since 2026-12-24 the source reads the previous day instead of last week and
keeps each reading per package and day in `npm_registry.package_downloads`, so
the history grows forward from that date. What is still missing is the backfill
of the years before it, which needs the `range` endpoint (365 days per request,
unscoped packages only in bulk) rather than the `point` endpoint in use.

Note that coverage is staggered by traffic: a package with at least 100
downloads a day is read every UTC day, the long tail every 30 days. A backfill
has to decide which packages get a full history, because a daily pass over all
4.77 million would already be about two million requests a day.

## Done when

- Daily downloads since 2015-01-10 are stored.
- The source reports real progress instead of an unknown backfill.
