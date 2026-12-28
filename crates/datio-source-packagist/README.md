---
source: packagist
name: Packagist
crate: datio-source-packagist
description: Registry metadata of the PHP package repository.
category: Technology / Software / FOSS
ecosystem: PHP
upstream: https://packagist.org
operator: Packagist Conductors (Private Packagist)
schema: packagist
queue: packagist
data_license: Not specified by Packagist (public metadata); package contents carry their own licenses
code_license: MIT
api_limit: At most 10 concurrent requests, 20 for static files; User-Agent with mailto= contact
bulk_data: None (no dump); bulk listing endpoints and static Composer metadata
status: draft
---

# Source Packagist

Source identity and the background observation collector live in `src/status.rs`.
They implement the shared [Datio Core](../datio-core/README.md) contract.
`records_total` counts active packages; initialization measures packages with
fetched details against the known catalog. Dashboard HTTP never queries these
catalog tables.

Registry metadata from [Packagist](https://packagist.org), the main Composer
repository for PHP: packages, versions, dependencies, maintainers, download
counts, favers and security advisories. Package contents are not collected.

- **Category:** Technology / Software / FOSS
- **Data license:** No explicit license for the registry metadata. Each package
  declares its own license (`version_license`, SPDX).

This source is part of [Datio](https://datio.one), a platform for open data,
and is built on [Moox](https://moox.org) as its base platform.

## Current

State of the code on 2026-12-27.

Packagist reports stored `repository` URLs to [`datio-source-repositories`](../datio-source-repositories/README.md). New writes report immediately. `HarvestRepositories` walks packages that already have a repository URL. Register `RepositoriesProvider` with this source.

### Setup

1. The default User-Agent already contains a `mailto=` contact. Override
   `PACKAGIST_USER_AGENT` only when a different contact is needed.
2. Optionally set `PACKAGIST_USERNAME` and `PACKAGIST_API_KEY` (both or none);
   they are sent as Bearer token to `packagist.org`.
3. Start the first import by hand: `laravel packagist:import-all`, or let the
   dispatcher take the index.

### Jobs

The jobs run on the queue `packagist`. Process supervision follows
[`moox-jobs`](../moox-jobs/README.md) and [`moox-schedule`](../moox-schedule/README.md).
`just queue-worker datio-worker` serves every platform queue, including `packagist`.
The scheduler dispatches the recurring jobs with `APP_ENV=production`.
Live Datio keeps that scheduler alive as `com.moox.schedule.datio-worker`.
`just scheduler datio-worker` is the manual start.

| Job | Does | Trigger |
|---|---|---|
| `DiscoverPackages` | Reads `list.json` with `type`, `repository` and `abandoned`; on `resync` revalidates both p2 files, 100 packages per job | dispatcher, resync |
| `FetchPackage` | `packages/{name}.json`: package, maintainers, download counts and all versions | missing or stale details |
| `FetchPackageMetadata`, `FetchPackageDevelopmentMetadata` | `p2/{name}.json` and `p2/{name}~dev.json` with `If-Modified-Since` | change feed, resync |
| `QueuePackageRefresh` | Takes the index if needed, then queues missing or week-old details | every minute |
| `SyncChanges` | Change feed `metadata/changes.json`; `resync` revalidates p2 | every 10 min, every mode |
| `FetchSecurityAdvisories` | First run `updatedSince=0`, later `updatedSince` | hourly |
| `FetchGlobalStatistics` | `statistics.json` | every 24 h |
| `FetchPopularPackages` | Walks `popular.json` for downloads and favers | daily |
| `DeriveDependents` | Rebuilds `dependents` from `dependencies` | daily |
| `HarvestRepositories` | Reports stored package repository URLs to the shared order table | every minute |
| `HarvestLaravelRepositories` | Reports the repositories of Laravel packages with priority, 5,000 packages checked per run | every minute until the catalog is checked, then again after a day |

A package counts as Laravel when a version requires `laravel/framework`,
`laravel/lumen-framework` or `illuminate/*` (including `require-dev`), when it
has the keyword `laravel`, or when its name contains `laravel`.

The development path differs: with `APP_ENV=local`, `laravel dev` starts its
own worker and the queue worker dispatches the recurring jobs every 30 seconds
instead of the scheduler.

API requests to `packagist.org` run up to 10 at a time. Static files on
`repo.packagist.org` run up to 20 at a time.

### Modes

The mode is derived from the data: whether the index exists, whether every
living package has details, and how old the change cursor is. There is no
`PACKAGIST_MODE`. The change feed runs in every mode.

### Data

- Schema `packagist`: `packages` → `versions` → `dependencies` (six Composer
  groups), `version_authors`, `version_keyword`, `version_license`;
  `package_maintainer` → `maintainers`; `download_statistics`, `dependents`,
  `security_advisories`, `statistics`, `sync_state`.
- Upstream values are upserted by identity; flexible metadata is kept in JSONB.
- `versions.data` retains suggestion lists (including free text) and custom
  license objects verbatim. Ordinary suggestion maps and license labels use
  the relational tables. A change of format replaces the previous representation.
- Deletions from the change feed set `deleted_at` on packages and versions. A 404 on the details JSON does the same.
- Dependents are derived from `dependencies`.
- The source does not provide REST routes.

### Client

`client::Packagist` (resolved from Laravel) wraps all read endpoints: `list`,
`popular`, `search`, `details`, `stats`, `dependents`, `changes`, `global`,
`advisories`, `updated` and `metadata`. `expand` restores minified p2 metadata
(Composer 2.0 diffs and `__unset`). Redirects are disabled; `next_page` only
follows links on the same scheme, host, port and path.

### Tests

`tests/fixtures/examples.json` holds small constructed cases based on the API
documentation, the Composer schema and the metadata minifier; they are not
captured live responses. `tests/package.rs` uses HTTP fakes and isolated
PostgreSQL copies. `tests/live.rs` is an ignored read-only smoke test.

## Configuration

Environment variables override the defaults. None is required.

| Variable | Default | Meaning |
|---|---|---|
| `PACKAGIST_ENABLED` | `true` | Enables the source |
| `PACKAGIST_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto=worker@datio.one)` | User-Agent; must contain `mailto=` with a real address |
| `PACKAGIST_USERNAME`, `PACKAGIST_API_KEY` | empty | Optional Bearer token for `packagist.org` |
| `PACKAGIST_TIMEOUT_SECONDS` | `30` | Request timeout |

## Limits and Policies

Per the [Packagist API documentation](https://packagist.org/apidoc):

- **Concurrency:** at most 10 concurrent requests, up to 20 if only static files
  are fetched. No per-second limit is published.
- **User-Agent:** must include `mailto=you@example.com`, so Packagist can reach
  the operator instead of blocking IPs.
- **Scheduling:** avoid jobs at midnight or at XX:00; use randomized times.
- **HTTP/2** should be used.
- **Preferred access:** the static Composer v2 metadata on `repo.packagist.org`.
  The dynamic JSON API is cached for 12 hours and should only be used where
  the static files are not enough.
- No registration or token is needed for read access.

## Sources

| Source | URL | Content | Freshness | Limit | Used today |
|---|---|---|---|---|---|
| Package list | `https://packagist.org/packages/list.json` (`?fields[]=type&fields[]=repository&fields[]=abandoned`) | All package names, optionally with type, repository and abandoned state | Live | API | Yes (names only) |
| Change feed | `https://packagist.org/metadata/changes.json?since=` | Updates (stable and `~dev`) and deletions; `resync` if the cursor is older than 24 h | Live | API | Yes |
| Composer v2 metadata | `https://repo.packagist.org/p2/{vendor}/{package}.json` | All tagged versions (minified, Composer format), `Last-Modified`, 304 support | Live | Static | Yes |
| Composer v2 dev metadata | `https://repo.packagist.org/p2/{vendor}/{package}~dev.json` | All branch versions | Live | Static | Yes |
| Package details | `https://packagist.org/packages/{vendor}/{package}.json` | Package, maintainers, downloads (total, monthly, daily), favers, GitHub data, dependents count and all versions | Cached 12 h | API | Yes |
| Download stats | `https://packagist.org/packages/{vendor}/{package}/stats.json` | Downloads (total, monthly, daily), version list | Cached | API | Yes |
| Popular packages | `https://packagist.org/explore/popular.json?per_page=100` | All packages ordered by last week's downloads, with download count and favers, 100 per page | Live | API | By hand only |
| Dependents | `https://packagist.org/packages/{vendor}/{package}/dependents.json?order_by=none` | Packages requiring this one, paginated | Live | API | By hand only |
| Security advisories | `https://packagist.org/api/security-advisories/?updatedSince=` | All advisories changed since a timestamp; `updatedSince=0` returns all | Live | API | Yes |
| Global statistics | `https://packagist.org/statistics.json` | Total downloads | Live | API | Yes |
| Search | `https://packagist.org/search.json` | Search by name, tag or type | Live | API | On demand only |
| Atom/RSS feeds | `https://packagist.org/feeds/packages.rss`, `/feeds/releases.rss` | Latest new packages and releases | Live | Static | No |
| OSV advisories | `https://osv-vulnerabilities.storage.googleapis.com/Packagist/all.zip` | All Packagist advisories in OSV format | Daily | Static | No |

## Specifics

- **There is no dump.** Everything beyond the package list comes per package.
- **The change feed expires.** It is kept for up to 24 hours. A cursor older
  than that only returns `resync`, which means: revalidate everything. The
  feed must therefore be polled at least daily in every mode.
- **Updates must be checked against the feed time.** The `Last-Modified` of a
  p2 file must be at least the `time` of the feed action; otherwise the mirror
  is still behind and the fetch is retried a few seconds later.
- **p2 and the details JSON overlap.** The details JSON already contains all
  tagged and branch versions. p2 only has versions; maintainers, downloads,
  favers and GitHub data are only in the details JSON.
- **`stats.json` repeats the details JSON.** Its download counts are the same
  as the `downloads` key of the details JSON.
- **`popular.json` covers the whole catalog.** It pages through every package
  with download count and favers, 100 per page. Because the order follows last
  week's downloads, packages can shift between pages during a pass.
- **Dependents can be derived.** `dependencies` already records which versions
  require which package names.
- **No download history.** Packagist only exposes current totals; a history
  only exists by recording them over time.

## Strategy

The mode is not configured. The code determines it from the state of the data:
whether the package list is complete, how many packages lack details, and how
old the change cursor is.

### Change log cursor

The change log is `metadata/changes.json`; its cursor is the returned
timestamp. The same rule applies in every mode:

1. The cursor is younger than 24 hours: read forward from it and apply the
   actions; updates fetch the named p2 file and check `Last-Modified` against
   the action time.
2. The cursor has expired (`resync`): revalidate every p2 file with
   `If-Modified-Since`, then continue from the new cursor.

The feed is polled in every phase and mode, including initialization, at
least every 10 minutes. It is a single cheap request.

### Initialization

1. **Index:** `list.json` with `type`, `repository` and `abandoned`, one
   request. Take the change cursor at the same time.
2. **Details:** `packages/{name}.json` for every package. One request delivers
   the package, its maintainers, downloads, favers and all versions, so there
   is no separate versions phase.
3. **Advisories:** `updatedSince=0`, one request for all advisories.

Requests run concurrently within the policy limits. Updates from the change
feed are applied alongside.

### Backfilling

Nothing remains after initialization. Download history cannot be backfilled;
it starts with the first recorded totals.

### Regular operation

- **Change feed:** at least every 10 minutes; for each changed package the
  named p2 file, `{package}.json` for tagged releases and `{package}~dev.json`
  for branches.
- **Downloads and favers:** `popular.json` for the whole catalog, daily.
- **Maintainers and GitHub data:** details JSON in a rotation, oldest first,
  once per week per package.
- **Advisories:** `updatedSince`, hourly.
- **Global statistics:** daily.
- **Dependents:** derived from `dependencies`, not fetched.
- Schedules use randomized minutes, never XX:00.

### Backlog

Follows the change log cursor rule. If the cursor expired, revalidating all p2
files uses the static-file limit of 20 concurrent requests; unchanged files
answer with 304.

### Data dump

Packagist publishes no dump.

### Configuration

No environment variable is required. Environment variables override the
config defaults.

| Variable | Default |
|---|---|
| `PACKAGIST_ENABLED` | `true` |
| `PACKAGIST_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto=worker@datio.one)` |

The `mailto=` address in the User-Agent is the contact address. Concurrency
and pacing follow the policy and are not configured.

### Not collected

Package contents, search results and the Atom/RSS feeds are not collected. The
source does not provide REST routes; its result is the `packagist` schema.

## Decisions and reasons

| Decision | Reason |
|---|---|
| Feed in every mode | It expires after 24 hours; skipping it forces a full revalidation. |
| Details JSON for initialization | One request per package delivers details and all versions; p2 would add two more requests for the same versions. |
| p2 for updates, including `~dev` | It is the source Packagist recommends, always current and static, with 304 support; the feed names stable and dev files separately. |
| `popular.json` for downloads and favers | About 5,000 requests for the whole catalog instead of one per package. |
| No `stats.json` | It repeats the download counts of the details JSON. |
| Dependents derived locally | The dependency data is already complete; fetching would cost one paginated walk per package. |
| Concurrency per policy, separate for static files | The policy allows 10 concurrent API requests and 20 for static files; a global 1 request per second is far below that. |
| Mode derived from data, not from the environment | An outage must switch to backlog by itself, not because someone edits `.env`. |
| Contact in the User-Agent | Required by Packagist in the `mailto=` form. |
| No REST routes | The goal is a complete and current `packagist` schema; serving it is not part of this source. |

## Next

Nothing planned.

## Known issues

Mistakes made so far, kept as lessons:

- **A job killed its own client.** `FetchPackage` carried no timeout, so it ran
  in the one-minute default, while the client is allowed three retries with a
  30-second transport timeout each — about ninety seconds for a single call.
  The mismatch stayed invisible as long as Packagist answered in 100
  milliseconds; when it went slow on 2026-12-24 the job was killed mid-request
  and landed in the failed jobs although nothing was wrong with the package.
  Every fetching job now has a timeout above its client's retry budget. A retry
  budget is part of a job's runtime, not of the request's.

- **A scheduled job existed without being scheduled.** `DeriveDependents` had a
  job, a command and a line in this table, but no entry in the production
  scheduler, so `dependents` was only rebuilt when someone ran
  `laravel packagist:dependents` by hand. It stood still from 2026-12-23 10:36
  until the registration was added. A job is only scheduled once the scheduler
  names it.

- **A deleted package was retried forever.** `FetchPackage` already recorded a
  package Packagist no longer serves as deleted, but the metadata jobs did not
  check the status: a `404` left an empty body that fell through to the
  metadata parser and failed as "Missing metadata", four tries per run and
  again after every six-hour refresh window. That single gap produced 1,179 of
  1,956 failed jobs. A `404` now marks the package deleted, and a response that
  omits the package reads as "no versions", the same as the empty array that
  was already accepted.

- **Phases blocked a feed that expires.** The change feed only keeps 24 hours;
  stopping it during initialization guarantees a full revalidation later.
- **Three requests per package where one suffices.** Details JSON, p2 and p2
  dev were all fetched, although the details JSON contains all versions.
- **A self-imposed limit far below the policy.** One request per second for
  all hosts, including static files, while the policy allows 10 and 20
  concurrent requests.
- **Queue priority starved the initialization.** The backfill queue sat behind
  a queue that is never empty, and the dispatcher waited for it to drain.
- **Old job chains kept running outside the mode logic.** Self-queuing chains
  survived the switch to `initializing` and did the actual work.
- **The mode was configured, not derived.** A manual setting cannot react to
  outages or to completed work.
- **The bulk endpoints were not used.** `list.json` fields, `popular.json` and
  `updatedSince=0` deliver catalog-wide data in few requests.

## License

- **Code:** MIT
- **Data:** Packagist publishes no explicit license for its registry metadata.
  The contents of each package are licensed by their authors, as declared in
  the package metadata.
