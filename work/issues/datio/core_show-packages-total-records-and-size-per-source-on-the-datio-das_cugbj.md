---
id: cugbj
title: Show packages, total records and size per source on the Datio dashboard
type: feature
status: active
priority: 4
scope:
- datio/datio-core
- datio/datio-worker
affects:
- datio/datio-source-*
parent: null
blocked_by: []
assignee: alf_claude_datio_source-statistics
github: null
---

# Show packages, total records and size per source on the Datio dashboard

## Description

The maintainer needs an overview per source on the Datio dashboard: available packages, total records and size. It should be visible soon, before the visual rework of the dashboard ([bbdyk](worker_convert-the-datio-dashboard-to-the-shared-admin-components-and-l_bbdyk.md), [xxau2](webshell_shared-shell_xxau2.md)). The numbers are calculated in the background once per hour, so that statistics do not load the server. Every source gets them, including future ones.

### What exists

The [status collectors](../../../crates/datio-core/README.md#collection) run every five minutes and already store `records_total` and `versions_total`. The dashboard shows them only inside an opened source. No source reports its total records or its size.

Measured on the live database on 2026-12-29. Size and records come from one query on the Postgres catalog, which took 55 ms for all sources together:

| Source | Packages | Total records (estimated) | Size | Of which indexes |
| --- | --- | --- | --- | --- |
| npm | 4.8 million | 68 million | 179 GB | 8 GB |
| crates.io | 430,000 | 1,154 million | 86 GB | 31 GB |
| Packagist | 486,000 | 101 million | 33 GB | 14 GB |
| Go | 3.2 million | 71 million | 32 GB | 13 GB |
| Repositories | 1.3 million orders | 2.6 million | 600 MB | 304 MB |
| GitHub | 28,000 repositories | 82,000 | 178 MB | 4 MB |

### Proposal

- **Definitions:** *Packages* is the main unit of a source, today's `records_total`, with a label from the source such as packages, crates, modules or repositories. *Total records* is the sum of rows in all tables of the source. *Size* is tables, indexes and TOAST data together.
- **One implementation in Datio Core.** A source only declares its database schema and the label of its main unit. A new source then gets the statistics without its own queries.
- **Read from the Postgres catalog.** Size comes from `pg_total_relation_size`, total records from the row estimate in `pg_class.reltuples`. Exact counts would read over a billion rows every hour. Total records are therefore stored and shown as estimated. Partitions count once.
- **One hourly job** on the `datio-status` queue, through the scheduler and the local tick like the status collection.
- **Separate storage.** `source_metrics` is replaced every five minutes, so hourly values need their own table in the `datio` schema with value, unit, accuracy and observation time. A failed run keeps the last good values.
- **Packages need no second count.** The hourly job copies `records_total` from the last observation.
- **Dashboard:** packages, total records and size directly in each source row, a total over all sources, and the time of the calculation. HTTP requests only read stored values.

### Limits

- The numbers are for the platform's own database. Files outside it, such as downloaded archives and dumps, are not included and the dashboard says so.
- The visual design stays minimal. The later rework reuses the same API.
- The daily growth history belongs to [dwnjv](worker_move-datio-to-worker-machine-and-reclaim-space_dwnjv.md). It should store the values of this job instead of measuring again.
- The cost of the existing five-minute collectors stays in [p65c7](source_collector-cost_p65c7.md).

## Done when

- Each installed source shows packages, total records and size in its dashboard row without opening it, and the dashboard shows the total.
- Estimated values are marked, and the time of the last calculation is visible.
- One hourly background job calculates the values for all sources. No HTTP request reads a source catalog or measures sizes.
- A source provides only its schema and label. A test shows this with a source that has no queries of its own.
- A failed calculation keeps the last values and is reported as a problem.
- Tests cover partitions, a missing schema, a disabled source and the API response.
- The Datio Core README documents the definitions, the interval and the table.
