---
source: repositories
name: Repositories
crate: datio-source-repositories
description: Shared fetch orders for repositories named by other sources.
category: Technology / Software / FOSS
ecosystem: Repositories
upstream: https://datio.one
operator: Datio
schema: repositories
queue: none
data_license: Derived from upstream source metadata
code_license: MIT
api_limit: None
bulk_data: None
status: draft
---

# Source Repositories

This source owns the shared order table for repository fetches. Packagist, crates.io, npm and Go report repository URLs here. GitHub reads pending GitHub orders from the same table.

## Current

The crate stores one order per host and path. GitHub paths keep `owner/repo`. Other hosts keep the full path and drop a trailing `/-/…` suffix. Common Git, SSH, `www.` and npm shorthand forms are accepted.

A worker that runs Packagist, crates.io, npm or Go must also register `RepositoriesProvider`. Those writes fail when the repositories schema is missing. `REPOSITORIES_ENABLED` gates status collection. Reporting still writes orders.

`repositories.order_sources` lists every source that reported an order. `reported_from` names the first one.

`take_due` hands out due orders and reserves them for one hour. Orders with a higher `priority` go first, then those that have been due the longest. `report_first` sets the priority, and a later `report` never lowers it. Packagist uses it for Laravel packages. Without a result the reservation doubles with every attempt, up to 256 hours, so an order that keeps failing does not hold up the others. A fetched, skipped or failed order is due again after 30 days. Reporting a URL again does not change when it is due.

Harvest jobs on the four registry sources fill the order table from URLs that are already stored. After migrate, that harvest is the first operating step. GitHub fetch starts from the due `github.com` rows.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `REPOSITORIES_ENABLED` | `true` | Enables status collection for this source |

## License

- **Code:** MIT
- **Data:** Orders are derived from the reporting sources.
