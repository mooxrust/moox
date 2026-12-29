---
source: go
name: Go modules
crate: datio-source-go
description: Module and version metadata of the public Go module ecosystem.
category: Technology / Software / FOSS
ecosystem: Go
upstream: https://proxy.golang.org
operator: Google (Go team)
schema: go_registry
queue: go
data_license: Not specified for index and proxy metadata; modules carry their own licenses; Go vulnerability database CC-BY-4.0
code_license: MIT
api_limit: No published limit; /cached-only recommended for bulk access
bulk_data: Index feed since 2019 (default or include=all); checksum database; no dump
status: draft
---

# Source Go modules

Source identity and the background observation collector live in `src/status.rs`.
They implement the shared [Datio Core](../datio-core/README.md) contract.
`records_total` counts known modules; initialization measures checked module
details, and backfill measures versions with both manifest and info checks.
Dashboard HTTP never queries these catalog tables.

Metadata of the public Go module ecosystem from the
[Go module mirror, index and checksum database](https://proxy.golang.org):
modules, versions, `go.mod` requirements and version origins. Module source
code is not collected.

- **Category:** Technology / Software / FOSS
- **Data license:** No explicit license for index and proxy metadata. Each
  module carries its own license. The Go vulnerability database is
  CC-BY-4.0.

This source is part of [Datio](https://datio.one), a platform for open data,
and is built on [Moox](https://moox.org) as its base platform.

## Current

State of the code on 2026-12-27.

Go reports repository URLs to [`datio-source-repositories`](../datio-source-repositories/README.md). The origin URL from `.info` is used when present. Without an origin, a module path is reported only when it is already a GitHub, GitLab or Bitbucket URL. `HarvestRepositories` walks stored modules and keeps its cursor in `go_registry.sync_state`. Register `RepositoriesProvider` with this source.

### Setup

1. `GO_ENABLED` defaults to `true`.
2. Start the index with `laravel go:sync`. The first run starts at the
   beginning of the index; later jobs resume from the saved cursor.

### Jobs

All jobs run on the queue `go`. Process supervision follows
[`moox-jobs`](../moox-jobs/README.md) and [`moox-schedule`](../moox-schedule/README.md).
`just queue-worker datio-worker` serves every platform queue, including `go`.
The scheduler dispatches the recurring jobs with `APP_ENV=production`.
Live Datio keeps that scheduler alive as `com.moox.schedule.datio-worker`.
`just scheduler datio-worker` is the manual start.

| Job | Does | Interval |
|---|---|---|
| `DiscoverModules` | Index feed from the cursor, up to 30 pages of 2,000 entries per job | every minute, every mode |
| `FetchModuleDetails` | `go.mod` and `.info` of the latest indexed version, `GO_MODULES_PER_JOB` modules per job | every minute |
| `FetchManifests` | Pending tagged versions newest first, then pseudo-versions newest first, `GO_VERSIONS_PER_JOB` per job | every minute |
| `FetchVulnerabilities` | Go vulnerability module index | daily |
| `HarvestRepositories` | Reports stored module repository URLs to the shared order table | every minute |

The development path differs: with `APP_ENV=local`, `laravel dev` starts its
own worker, and the queue worker dispatches the recurring jobs every
30 seconds instead of the scheduler.

Requests run concurrently at the pace in [Pace](#pace) and back off on 429 or
5xx. The User-Agent includes a contact. The proxy is read through
`/cached-only`. The index is read without `include=all`. A version that
`/cached-only` does not serve keeps its row with
`manifest_status='unavailable'`, because the index still lists it.

### Modes

The first time every known module has its details, `FetchModuleDetails` records
it in `sync_state.finalized_at`. Modules the index adds later are regular work
and do not return the source to initializing.

The mode is derived from index progress, `finalized_at`, pending manifests and
lag. There is no `GO_MODE`. The index runs in every mode.

### Data

- Schema `go_registry`: `modules` (path, `details_checked_at`), `versions`
  (`indexed_at`, `manifest_status` `pending`/`parsed`/`unavailable`/`unparsed`,
  `go_mod`, `go_version`, `toolchain`, `dependencies` as JSONB, `info`,
  `index_extra` for index fields the source does not know),
  `vulnerabilities` (one row per module of the vulnerability index with its
  whole entry; `removed_at` marks a module that left the index),
  `sync_state` (cursor, counters, `caught_up`, `finalized_at`).
- All received data is stored. Only NUL bytes are removed, because Postgres
  cannot store them.
- The source does not provide REST routes.

## Configuration

Environment variables override the defaults. None is required.

| Variable | Default | Meaning |
|---|---|---|
| `GO_ENABLED` | `true` | Enables the source |
| `GO_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)` | User-Agent with contact |
| `GO_CONCURRENCY` | `24` | Requests in flight |
| `GO_MODULES_PER_JOB` | `1200` | Modules per `FetchModuleDetails` run |
| `GO_VERSIONS_PER_JOB` | `2000` | Versions per `FetchManifests` run |

The last three set the pace, together with the worker's slot count. See
[Pace](#pace).

## Pace

The proxy publishes no rate limit, so the pace is a choice. Why it is capped
where it is, which variables set it, and what to change after the line is
replaced: [Datio Worker — Pace](../../blueprints/datio-worker/README.md#pace).

What this source contributes to that picture, measured on 2026-12-24 from a
random sample of 15 live versions: a `.mod` and an `.info` together average
**305 bytes**, so all 67.8 million versions are only about 21 GB. Bandwidth is
not what makes the history long, the request count is: two requests per version
are 136 million requests. `FetchModuleDetails` takes about 5 seconds for 1,200
modules because most modules in a batch need no request at all, which makes it
both the largest and the cheapest of the three jobs; `FetchManifests` takes
about 22 seconds for 480 versions.

Measured on 2026-12-29 with 68 million versions, about 23 of the 30 seconds of a
`FetchManifests` run went into choosing 320 versions, because no index matched
the order and every run read the whole table. The partial index `versions_queue`
now holds the pending versions in fetch order. Its expression, its condition and
the query in `FetchManifests` must stay identical, or Postgres falls back to
reading the table. All requests of a run share one HTTP client and its
connections.

Requests are kept in flight individually, not in waves, so one slow version
does not hold up the rest of its batch. Fetching and storing are kept apart:
the requests run concurrently, the writes run one after another, so a batch
cannot take more database connections than the job holds.

## Limits and Policies

Per [proxy.golang.org](https://proxy.golang.org):

- **No published rate limit** for the index or the proxy.
- **Bulk access** should use the `/cached-only` endpoint of the proxy; it
  returns only cached content, at the cost of missing some rarely used
  modules.
- **User-Agent:** no requirement is published.
- **Privacy:** requests are governed by the
  [privacy policy](https://proxy.golang.org/privacy).
- No registration or token is needed.

## Sources

| Source | URL | Content | Freshness | Limit | Used today |
|---|---|---|---|---|---|
| Index | `https://index.golang.org/index?since=&limit=2000` | The module versions the proxy can currently serve, with the time it first cached them, since 2019-04-10, chronological | Live | None published | Yes |
| Index, all | same with `include=all` | Additionally the versions that are only left in the checksum database; together every version the proxy or checksum database ever served | Live | None published | No |
| Version list | `https://proxy.golang.org/{module}/@v/list` | All versions of a module | Live | None published | No |
| Version info | `https://proxy.golang.org/cached-only/{module}/@v/{version}.info` | Version, time and origin (VCS, URL, commit, ref) | Immutable | None published | Yes |
| Latest version | `https://proxy.golang.org/{module}/@latest` | Like `.info`, for the latest version | Live | None published | No |
| go.mod | `https://proxy.golang.org/cached-only/{module}/@v/{version}.mod` | Requirements, Go version, toolchain, retractions | Immutable | None published | Yes |
| Module source | `https://proxy.golang.org/{module}/@v/{version}.zip` | The complete module | Immutable | None published | No |
| Checksum database | `https://sum.golang.org` (`/latest`, tiles) | Append-only transparency log of all module versions and their hashes | Live | None published | No |
| Vulnerability database | `https://vuln.go.dev/index/modules.json`, `/ID/{id}.json` | All Go vulnerabilities in OSV format | Live | Static | Yes |
| OSV advisories | `https://osv-vulnerabilities.storage.googleapis.com/Go/all.zip` | The same, as one archive | Daily | Static | No |
| deps.dev (Google) | `https://api.deps.dev/v3/systems/go/...`, BigQuery dataset `deps_dev_v1` | Versions, resolved dependency graphs, licenses, advisories | About hourly | Third party | No |

## Specifics

- **The default index lists what the proxy can serve.** Without
  `include=all` it contains the versions the proxy currently has cached. Only
  with `include=all` is it a complete, permanent log of every version ever
  served, including those left only in the checksum database.
- **The cursor does not expire.** The index starts in 2019 and is read by
  timestamp; a cursor stays valid. It only records additions.
- **Versions can drop out of the proxy.** Authors hide versions by retracting
  them in the `go.mod` of a later version; the proxy keeps those. Modules
  without a suitable license are only cached temporarily and can become
  unavailable; their checksums stay in the checksum database.
- **The index already has version and time.** `.info` only adds the origin
  (repository URL, commit, ref).
- **Requirements cost one request per version.** `go.mod` is only available per
  version from the proxy; there is no bulk source except deps.dev.
- **`/cached-only` can miss rare modules.** Such versions answer with an error
  instead of being fetched from the origin.
- **There are no download counts** in any Go source.

## Strategy

The mode is not configured. The code determines it from the state of the data:
whether the index is caught up, how many modules lack details and how many
versions lack `go.mod`.

### Change log cursor

The change log is the index; its cursor is the timestamp of the last processed
entry. The cursor never expires, so the rule is the same in every mode: read
forward from the cursor until the index is caught up. The index is polled in
every mode, including initialization.

### Catalog

The catalog is what the default index lists (without `include=all`) and what
the proxy serves from `/cached-only`. Versions that the proxy no longer serves
from its cache, and versions only known to the checksum database, are not part
of the catalog.

### Initialization

1. **Index:** the default index from the beginning, every module and version
   it lists.
2. **Details:** for every module, `go.mod` and `.info` of its latest version.

### Backfilling

`go.mod` and `.info` for all other versions. Tagged versions come first, newest
first, so that the versions in use are covered before the history.
Pseudo-versions, which name single commits, follow. In a sample on 2026-12-29
they were about 57 % of the pending versions. Requests run concurrently and
back off on 429 or 5xx.

### Regular operation

- **Index:** every minute.
- **New versions:** a new tagged version gets `go.mod` and `.info` right after it
  appears in the index, a new pseudo-version once no tagged version is pending.
- **Vulnerabilities:** the Go vulnerability database, daily.

### Backlog

Follows the change log cursor rule at the full pace; new versions from the gap
get their `go.mod` and `.info` in the same order as the backfill.

### Data dump

The Go project publishes no dump. deps.dev offers a bulk dataset as a third
party; it is not used.

### Configuration

No environment variable is required. Environment variables override the
config defaults.

| Variable | Default |
|---|---|
| `GO_ENABLED` | `true` |
| `GO_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)` |

The `mailto:` address in the User-Agent is the contact address.

### Not collected

Module source code, pkg.go.dev pages and deps.dev data are not collected. The
source does not provide REST routes; its result is the `go_registry` schema.

## Decisions and reasons

| Decision | Reason |
|---|---|
| Index polled in every mode | It is the only change log and costs one request per 2,000 entries. |
| Latest version first, history in backfilling | The latest `go.mod` describes a module; the full history is large and less urgent. |
| Tagged versions before pseudo-versions, newest first | Tagged and recent versions are the ones in use. |
| `/cached-only` for bulk access | Recommended by the Go team; avoids slow fetches from the origin. |
| Default index, no `include=all`; uncached versions excluded | The catalog contains what the proxy actually serves; versions without content cannot be described. |
| Concurrency with backoff instead of 1 request per second | No limit is published; the fixed pace makes the history take years. |
| Vulnerability database collected | It is small, complete, static and CC-BY-4.0. |
| deps.dev not used | Third-party data with its own terms; the native sources cover the catalog. |
| Contact in the User-Agent | No requirement, but it lets the Go team reach the operator instead of blocking. |
| Mode derived from data, not from the environment | An outage must switch to backlog by itself, not because someone edits `.env`. |
| No REST routes | The goal is a complete and current `go_registry` schema; serving it is not part of this source. |

## Next

Nothing planned.

## Known issues

Mistakes made so far, kept as lessons:

- **A version without a manifest was deleted from the catalog.** The index
  lists the version, so dropping the row contradicted the index, lost the
  version for good and let the `manifests_unavailable` counter report zero
  although the status existed in the schema. A missing manifest is now recorded
  on the version as `unavailable`.

- **A withheld module stopped every module.** Only `404` and `410` counted as
  absent, so the `403` the proxy returns for a module path it refuses to serve
  became a job error. Because the batch is ordered by module id, the lowest
  such id failed the whole batch before anything after it was reached, and the
  module was never marked checked. One module froze the detail pipeline for
  about twenty hours. A `403` is now absent like `404` and `410`.

- **Phases blocked the index.** New versions stop arriving for as long as the
  details phase runs.
- **The versions phase was planned per request.** Two requests per version for
  the whole history at one request per second is a plan for years.
- **A self-imposed limit without a published one.** The pace was chosen, not
  required.
- **`.info` is fetched for data the index already has.** Only the origin is
  new.
- **The mode was configured, not derived.** A manual setting cannot react to
  outages or to completed work.

## License

- **Code:** MIT
- **Data:** No explicit license for index and proxy metadata. Each module
  carries its own license. The Go vulnerability database is
  [CC-BY-4.0](https://creativecommons.org/licenses/by/4.0/).
