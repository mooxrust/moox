---
id: es465
title: Trigger the scheduler through a URL on shared hosting
type: feature
status: open
priority: 5
scope: [moox/moox-schedule]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Trigger the scheduler through a URL on shared hosting

## Description

The shared-hosting mode in the [Moox Schedule README](../../../crates/moox-schedule/README.md) is not implemented: a token-protected URL that runs `schedule:run`. Moox Jobs already has its own URL for the queue tick and can serve as a template.

## Done when

- A URL with a valid token runs due tasks once, other requests are rejected.
- The README describes the settings.
