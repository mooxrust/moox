---
id: p65c7
title: Reduce the cost of the status collectors
type: task
status: open
priority: 6
scope: [datio/datio-source-*]
affects: []
parent:
blocked_by: []
assignee:
github:
---

# Reduce the cost of the status collectors

## Description

Collectors reconcile several catalog counts in the background. As the sources grow, more counters can be maintained within transactions, as Go already does. Reconciliation never moves back into HTTP requests.

### Measured on 2027-01-01

While the database ran on the external disk on 2027-01-01 (`dinbs`), the collectors were close to their limit. Every five minutes they count large tables in full, for example the pending Go versions (68 million rows) and the Packagist versions joined with their packages. Within ten minutes, 13 collector runs succeeded in 66 seconds on average and up to 125, five were retried and one failed for good. Each statement is cancelled after 120 seconds, and the status of that source then stays outdated. On the internal disk, a run took about 28 seconds. The same reads also slow down the imports.

## Done when

- Collectors stay well within their time budget as the catalogs grow.
