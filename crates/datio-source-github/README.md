---
source: github
name: GitHub
crate: datio-source-github
description: GitHub repository metadata for orders on github.com.
category: Technology / Software / FOSS
ecosystem: GitHub
upstream: https://github.com
operator: GitHub
schema: github
queue: github
data_license: GitHub API Terms
code_license: MIT
api_limit: Authenticated REST 5,000 requests/hour
bulk_data: None
status: draft
---

# Source GitHub

This source fetches public GitHub repository records for pending orders whose host is `github.com`. It stores fetched values only.

## Current

`QueueFetches` takes pending GitHub orders and dispatches `FetchRepository`. The job calls `GET /repos/{owner}/{repo}` and stores stars, forks, watchers, open issues, language, license, archive state and timestamps.

Contributor identities are not stored.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `GITHUB_ENABLED` | `true` | Enables the source |
| `GITHUB_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto=worker@datio.one)` | User-Agent |
| `GITHUB_TOKEN` | empty | Optional token for the authenticated rate limit |
| `GITHUB_TIMEOUT_SECONDS` | `30` | Request timeout |
| `GITHUB_ORDERS_PER_JOB` | `30` | Orders queued per dispatcher run |

## License

- **Code:** MIT
- **Data:** GitHub API Terms. Confirm Acceptable Use before republishing.
