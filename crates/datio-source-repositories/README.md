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

The crate stores one order per host and path. A successful GitHub fetch writes `fetched_at` and `fetch_status`.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `REPOSITORIES_ENABLED` | `true` | Enables the source |

## License

- **Code:** MIT
- **Data:** Orders are derived from the reporting sources.
