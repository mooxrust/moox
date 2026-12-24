---
source: npm
name: npm
crate: datio-source-npm
description: Registry metadata of the JavaScript package registry.
category: Technology / Software / FOSS
ecosystem: JavaScript
upstream: https://www.npmjs.com
operator: GitHub (Microsoft)
schema: npm_registry
queue: npm
data_license: Not specified by npm (public metadata); package contents carry their own licenses
code_license: MIT
api_limit: No published limit; 429 when exceeded
bulk_data: Change feed and document list via replicate.npmjs.com; bulk download counts; no dump
status: draft
---

# Source npm

Source identity and the background observation collector live in `src/status.rs`.
They implement the shared [Datio Core](../datio-core/README.md) contract.
`records_total` counts active packages; initialization measures enriched package
details. Historical download backfill remains explicitly unknown rather than
treating a recent download count as complete history. Dashboard HTTP never queries
these catalog tables.

Registry metadata from [npm](https://www.npmjs.com), the package registry of
JavaScript: packages, versions, maintainers, dist-tags and download counts.
Package contents (tarballs) are not collected.

- **Category:** Technology / Software / FOSS
- **Data license:** No explicit license for the registry metadata. Each package
  declares its own license in its metadata.

This source is part of [Datio](https://datio.one), a platform for open data,
and is built on [Moox](https://moox.org) as its base platform.

## Current

State of the code on 2026-12-23.

### Setup

1. `NPM_ENABLED` defaults to `true`.
2. Start the change feed with `laravel npm:sync`. Discovery resumes from the
   saved sequence.

### Jobs

All jobs run on the queue `npm`. Process supervision follows
[`moox-jobs`](../moox-jobs/README.md) and [`moox-schedule`](../moox-schedule/README.md).
`just queue-worker datio-worker` serves every platform queue, including `npm`.
The scheduler dispatches the recurring jobs with `APP_ENV=production`.
Live Datio keeps that scheduler alive as `com.moox.schedule.datio-worker`.
`just scheduler datio-worker` is the manual start.

| Job | Does | Interval |
|---|---|---|
| `DiscoverPackages` | `_changes` from the saved sequence, up to 30 pages of 1,000 changes per job | every minute, every mode |
| `FetchPackages` | Full packument of pending packages, eight at a time | every minute |
| `RefreshDownloads` | Last week's downloads, 128 unscoped packages per request | every 5 min |
| `FetchAdvisories` | OSV npm archive | daily |

The development path differs: with `APP_ENV=local`, `laravel dev` starts its
own worker, and the queue worker dispatches the recurring jobs every
30 seconds instead of the scheduler.

Requests run concurrently and back off on 429 or 5xx. The User-Agent includes
a contact. Packuments over 128 MiB are rejected.

### Modes

The mode is derived from feed progress, pending packuments, download coverage
and lag. There is no `NPM_MODE`. The change feed runs in every mode.

### Data

- Schema `npm_registry`: `packages` (name, `sequence`, `deleted`,
  `details_pending`, `details_after`, `refreshed_at`, description, latest,
  maintainers, `version_count`, downloads with start and end,
  `downloads_checked_at`, `change_extra`), `versions` (version,
  `published_at`, metadata as JSONB), `sync_state` (sequence, `caught_up`,
  `finalized_at`).
- A deleted entry in the change feed clears the package data and deletes its
  versions.
- Unpublished packuments are stored as deleted.
- The source does not provide REST routes.

## Configuration

Environment variables override the defaults. None is required.

| Variable | Default | Meaning |
|---|---|---|
| `NPM_ENABLED` | `true` | Enables the source |
| `NPM_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)` | User-Agent with contact |

## Limits and Policies

- **No published rate limit** for the registry, the replication endpoint or
  the downloads API; excessive use is answered with 429.
- **Downloads API** ([documentation](https://github.com/npm/registry/blob/main/docs/download-counts.md)):
  bulk queries take at most 128 packages and 365 days; scoped packages are not
  supported in bulk. Single queries return at most 18 months. Data starts on
  2015-01-10 and is updated once a day after UTC midnight.
- **Replication endpoint:** `_changes` does not support `include_docs`; every
  changed package needs its own packument request.
- **Registry responses** are cached on the CDN for 5 minutes.
- **User-Agent:** no requirement is published.
- No registration or token is needed for read access.

## Sources

| Source | URL | Content | Freshness | Limit | Used today |
|---|---|---|---|---|---|
| Change feed | `https://replicate.npmjs.com/_changes?since=&limit=` | Every change with sequence, name, revision and deleted flag | Live | None published | Yes |
| Document list | `https://replicate.npmjs.com/_all_docs` | All package names with current revision, paginated | Live | None published | No |
| Registry status | `https://replicate.npmjs.com/` | Document count and current sequence | Live | None published | No |
| Packument | `https://registry.npmjs.org/{name}` | Everything about a package: all versions, times, maintainers, dist-tags, README | 5 min CDN cache | None published | Yes |
| Packument, abbreviated | same, with `Accept: application/vnd.npm.install-v1+json` | Versions, dependencies and dist only; much smaller | 5 min CDN cache | None published | No |
| Downloads, total | `https://api.npmjs.org/downloads/point/{period}/{a,b,c}` | Total per period; up to 128 unscoped packages per request | Daily | 429 | Yes |
| Downloads, daily | `https://api.npmjs.org/downloads/range/{start:end}/{name}` | Downloads per day since 2015-01-10; 365 days in bulk, 18 months single | Daily | 429 | No |
| Downloads per version | `https://api.npmjs.org/versions/{name}/last-week` | Last 7 days per version only | Daily | 429 | No |
| Advisories | `https://registry.npmjs.org/-/npm/v1/security/advisories/bulk` | Advisories for given package versions (POST) | Live | None published | No |
| OSV advisories | `https://osv-vulnerabilities.storage.googleapis.com/npm/all.zip` | All npm advisories in OSV format | Daily | Static | Yes |
| deps.dev (Google) | `https://api.deps.dev/v3/systems/npm/...`, BigQuery dataset `deps_dev_v1` | Versions, resolved dependency graphs, licenses, advisories | About hourly | Third party | No |

## Specifics

- **There is no dump.** The bulk path is `_changes` from sequence 0 or
  `_all_docs`; both only name packages, the content needs one packument per
  package.
- **The change feed is a permanent log.** It starts at sequence 0 and does not
  expire. It includes deletions.
- **Unpublished packages keep a document.** Their packument has
  `time.unpublished` and no `versions`; they are deletions, not errors.
- **The packument contains all versions.** There is no separate versions call.
- **Packuments can be very large.** Some exceed 100 MB because of the number of
  versions and READMEs.
- **Downloads have a history.** Daily counts reach back to 2015-01-10 and can
  be fetched in bulk for unscoped packages.
- **Scoped packages cannot be bulk-queried** for downloads; each needs its own
  request.
- **Many packages are deleted.** The feed names far more packages than are
  alive.

## Strategy

The mode is not configured. The code determines it from the state of the data:
whether the change feed is caught up, how many packages lack a packument, and
how far the download history reaches.

### Change log cursor

The change log is `_changes`; its cursor is the sequence. The feed never
expires, so the rule is the same in every mode: read forward from the cursor
until caught up. The feed is polled in every mode, including initialization.

### Initialization

1. **Index:** `_changes` from sequence 0, every package name with its deleted
   state.
2. **Details:** the packument of every living package. It contains all
   versions, so there is no separate versions phase. Unpublished packages are
   stored as deleted.

Requests run concurrently and back off on 429 or 5xx.

### Backfilling

- **Current downloads:** last week's totals for every package; unscoped
  packages 128 per request, scoped packages one by one.
- **Download history:** daily counts back to 2015-01-10; unscoped packages in
  bulk, 365 days per request.

### Regular operation

- **Change feed:** every minute; the packument of each changed package.
- **Downloads:** the previous day for every package, once a day after UTC
  midnight, in bulk where possible.
- **Advisories:** the OSV archive, daily.

### Backlog

Follows the change log cursor rule at the full pace. Changed packages are
deduplicated, so each packument is fetched once for the whole gap.

### Data dump

npm publishes no dump.

### Configuration

No environment variable is required. Environment variables override the
config defaults.

| Variable | Default |
|---|---|
| `NPM_ENABLED` | `true` |
| `NPM_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)` |

The `mailto:` address in the User-Agent is the contact address.

### Not collected

Package tarballs, downloads per version and deps.dev data are not collected.
The source does not provide REST routes; its result is the `npm_registry`
schema.

## Decisions and reasons

| Decision | Reason |
|---|---|
| Feed in every mode | It is the only change log and cheap; stopping it only grows the backlog. |
| Full packument, no separate versions phase | It already contains all versions and everything else. |
| Unpublished packages are deletions | They have no versions; treating them as errors retries them forever. |
| Bulk download queries | 128 packages per request instead of one. |
| Download history in backfilling | It reaches back to 2015 and is the only way to get it. |
| OSV archive for advisories | One file for all npm advisories instead of per-version queries. |
| Concurrency with backoff instead of 1 request per second | No limit is published; the fixed pace makes initialization take half a year. |
| Contact in the User-Agent | No requirement, but it lets npm reach the operator instead of blocking. |
| Mode derived from data, not from the environment | An outage must switch to backlog by itself, not because someone edits `.env`. |
| No REST routes | The goal is a complete and current `npm_registry` schema; serving it is not part of this source. |

## Next

Download history back to 2015-01-10 is not stored yet. Current weekly totals
use the bulk endpoint.

## Known issues

Mistakes made so far, kept as lessons:

- **Phases blocked the change feed.** The backlog grows for as long as the
  details phase runs.
- **Unpublished packages were treated as errors.** The same packages fail
  again and again and fill the failed jobs.
- **Downloads were fetched one by one.** The bulk endpoint takes 128 packages
  per request.
- **A self-imposed limit without a published one.** The pace was chosen, not
  required, and turned initialization into months.
- **The mode was configured, not derived.** A manual setting cannot react to
  outages or to completed work.

## License

- **Code:** MIT
- **Data:** npm publishes no explicit license for its registry metadata. The
  contents of each package are licensed by their authors, as declared in the
  package metadata.
