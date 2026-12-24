---
id: cga12
title: Support Laravel Cloud managed queues as a queue mode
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

# Support Laravel Cloud managed queues as a queue mode

## Description

Laravel Cloud managed queues are backed by SQS. Cloud provisions the queues, stores failed jobs in its dashboard and scales the workers. The target and the differences from SQS are in the [Moox Jobs README](../../../crates/moox-jobs/README.md#sqs-and-cloud).

## Done when

- Moox Jobs runs on Cloud without starting its own worker, as the README describes.
