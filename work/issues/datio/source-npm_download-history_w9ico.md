---
id: w9ico
title: Store the npm download history back to 2015
type: feature
status: open
priority: 3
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

## Done when

- Daily downloads since 2015-01-10 are stored.
- The source reports real progress instead of an unknown backfill.
