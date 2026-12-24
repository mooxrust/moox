---
id: j6kbi
title: Support Amazon SQS as a queue mode
type: feature
status: open
priority: backlog
scope: [moox/moox-jobs]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Support Amazon SQS as a queue mode

## Description

Jobs live in Amazon SQS, failed jobs stay in `failed_jobs` unless discarded, and the platform runs `queue:work`. The target and the differences from Cloud are in the [Moox Jobs README](../../../crates/moox-jobs/README.md#sqs-and-cloud).

## Done when

- Status, control and worker work in SQS mode as the README describes.
