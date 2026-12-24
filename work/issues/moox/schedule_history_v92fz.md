---
id: v92fz
title: Record the run history of scheduled tasks
type: feature
status: open
priority: 4
scope: [moox/moox-schedule]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Record the run history of scheduled tasks

## Description

Spatie Schedule Monitor is the expected store for starts, completions, failures and runtimes, see the [Moox Schedule README](../../../crates/moox-schedule/README.md). It is not integrated.

## Done when

- Every run is recorded with start, end and result.
- The history can be read through the API.
