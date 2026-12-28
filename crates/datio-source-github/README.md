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

`QueueFetches` takes the GitHub orders that have been due the longest and dispatches `FetchRepository`. The job calls `GET /repos/{owner}/{repo}` and stores stars, forks, watchers, open issues, language, license, archive state and timestamps. NUL bytes are removed, because Postgres rejects them.

GitHub rows are keyed by `github_id`. Each order keeps its own link, so a renamed repository can satisfy both the old and the new order.

The client honours `Retry-After`, `X-RateLimit-Remaining` and `X-RateLimit-Reset`. A rate limit pauses dispatch and leaves the order without a result, so it is tried again. A shorter wait never ends a longer pause. A 403 whose body mentions a rate limit is treated as a secondary limit and pauses for at least one minute. HTTP 401 pauses dispatch for one hour. Permanent 4xx responses mark the order `failed`. HTTP 404 marks it `skipped`. Without `GITHUB_TOKEN` the dispatcher queues one order per run.

Every answer is kept in `github.responses` with its order, status, body and time, including errors. A refresh therefore adds a state instead of replacing the earlier one. Measured on 37 repositories, one answer takes about 3 kB, so the full pace of 30 requests per minute adds about 4 GB per month. The `data` column of `github.repositories` holds the latest whole response, following the [Datio storage rule](../datio-core/README.md#stored-data). The owner login, account ID and type (`User` or `Organization`) are also columns. They come from the same response, so no further request is made for the owner. Contributors are not part of that response and are not fetched.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `GITHUB_ENABLED` | `true` | Enables the source |
| `GITHUB_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto=worker@datio.one)` | User-Agent |
| `GITHUB_TOKEN` | empty | Token for the authenticated rate limit. Without it the unauthenticated limit applies |
| `GITHUB_TIMEOUT_SECONDS` | `30` | Request timeout |
| `GITHUB_ORDERS_PER_JOB` | `30` | Orders queued per dispatcher run when a token is set |

## License

- **Code:** MIT
- **Data:** GitHub API Terms. Confirm Acceptable Use before republishing.
