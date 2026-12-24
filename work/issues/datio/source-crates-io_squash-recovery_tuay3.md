---
id: tuay3
title: Verify the crates.io recovery after an index squash in live operation
type: task
status: open
priority: 3
scope: [datio/datio-source-crates-io]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Verify the crates.io recovery after an index squash in live operation

## Description

After a squash of the Git index, the worker reads the missing history from the archive repository. This is implemented, but has not been verified with a live squash.

## Done when

- A recovery after a real squash, or a replay of one against live data, loses no changes.
