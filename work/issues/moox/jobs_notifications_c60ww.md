---
id: c60ww
title: Notify operators about failures and stale workers
type: feature
status: open
priority: 4
scope: [moox/moox-jobs]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Notify operators about failures and stale workers

## Description

There is no notification or mail path for failed jobs, stale workers or monitoring incidents. Operators only notice them when they open the UI.

## Done when

- The events that notify, and their recipients, are configurable.
- Repeated events do not flood the recipient.
