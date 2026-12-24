---
id: p65c7
title: Reduce the cost of the status collectors
type: task
status: open
priority: backlog
scope: [datio/datio-source-*]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Reduce the cost of the status collectors

## Description

Collectors reconcile several catalog counts in the background. As the sources grow, more counters can be maintained within transactions, as Go already does. Reconciliation never moves back into HTTP requests.

## Done when

- Collectors stay well within their time budget as the catalogs grow.
