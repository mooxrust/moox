---
source: crates-io
name: crates.io
crate: datio-source-crates-io
description: Registry metadata of the Rust package registry.
category: Technology / Software / FOSS
ecosystem: Rust
upstream: https://crates.io
operator: Rust Foundation
schema: crates_io
queue: crates-io
data_license: Not specified by crates.io (public metadata); package contents carry their own licenses
code_license: MIT
api_limit: 1 request per second, identifying User-Agent
bulk_data: Daily database dump, daily download archive, Git index
status: draft
---

# Source crates.io

Source identity and the background observation collector live in `src/status.rs`.
They implement the shared [Datio Core](../datio-core/README.md) contract.
`records_total` counts active crates; initialization is complete after the dump,
catch-up measures pending crate changes, and historical backfill measures covered
days toward 2014-11-11. Dashboard HTTP never queries these catalog tables.

Registry metadata from [crates.io](https://crates.io), the package registry of
the Rust programming language: crates, versions, dependencies, owners,
categories, keywords and download statistics. Package contents (crate files,
READMEs) are not collected.

- **Category:** Technology / Software / FOSS
- **Data license:** No explicit license for the registry metadata. Each crate
  declares its own license (`versions.license`, SPDX).

This source is part of [Datio](https://datio.one), a platform for open data,
and is built on [Moox](https://moox.org) as its base platform.

## Current

State of the code on 2026-12-27.

crates.io reports stored `repository` URLs to [`datio-source-repositories`](../datio-source-repositories/README.md). Dump import harvests the catalog. Later crate writes report immediately. `HarvestRepositories` continues from the stored crate id. Register `RepositoriesProvider` with this source.

### Setup

Before upgrading an existing database, stop the dump importer and archive
writer and take a backup. The one-time partition migration copies all download
rows and builds a new primary key before dropping the original table in the
same transaction. Allow space for both copies, index builds and WAL. Reads
can continue during the copy. The importer needs schema creation and table
ownership privileges. Use `CRATES_IO_TEST_DATABASE_URL` for an isolated
PostgreSQL test database.

1. The dump is downloaded and imported by `ImportDump`, or by hand with
   `laravel crates-io:import-dump /path/to/db-dump.tar.gz`. Re-import replaces
   dump tables and keeps download history older than the new 90-day window.
   The first import seeds the archive cursor from the earliest download date
   in the dump. Existing archive progress stays unchanged. Catalog query
   statistics are refreshed before the import commits.
2. The default User-Agent already contains a `mailto:` contact.

### Jobs

All jobs run on the queue `crates-io`. Process supervision follows
[`moox-jobs`](../moox-jobs/README.md) and [`moox-schedule`](../moox-schedule/README.md).
`just queue-worker datio-worker` serves every platform queue, including `crates-io`. With
`APP_ENV=local` the queue worker dispatches the recurring jobs every 30
seconds; in other environments the scheduler does.

crates.io creates its dump at 02:00 UTC and publishes it about ten minutes
later, so the import runs at 03:00 UTC (04:00 CET, 05:00 CEST). The local
worker imports immediately when no snapshot exists. Afterwards it imports once
per UTC day after 03:00, and only while the stored snapshot predates that day.

| Job | Does | Interval | API |
|---|---|---|---|
| `ImportDump` | Downloads and imports the daily dump | daily at 03:00 UTC | no (CDN) |
| `DiscoverChanges` | Reads the Git index when it is cloned, and `recent-updates` for crate metadata | every 5 min | yes, for owners and crate fields |
| `RefreshCrates` | Fetches metadata and owners for pending crates; applies sparse-index dependencies and yanks in the same transaction | every minute | metadata and owners |
| `RefreshVersions` | Finishes pending versions by crate from the sparse index | every minute | no |
| `RefreshRegistry` | Categories and registry totals | hourly | yes |
| `RefreshDownloadArchive` | Walks the archive backwards toward 2014-11-11 and skips missing days | hourly | no (CDN) |
| `HarvestRepositories` | Reports stored crate repository URLs to the shared order table | every minute | no |

All API requests share one budget of 1 request per second, tracked in
`crates_io.api_requests`. Every API response is stored whole in
`crates_io.api_responses`, and every fetched sparse index file in
`crates_io.index_files`, one row per crate with all lines and fields. Only NUL
bytes are removed, because Postgres cannot store them. Index files appear as
crates change; for all crates the table would take about 1.5 GB. There is no catalog rotation.

### Modes

The mode is derived from the dump, pending crates, archive progress and change
lag. There is no `CRATES_IO_MODE`. The change log runs as soon as a dump exists.

### Data

- Crates created through the API receive negative local IDs
  (`crates_io.local_id`), because their real ID is only known from the next
  dump.
- The download archive starts the day before the dump window and moves
  backwards to 2014-11-11. It prefetches up to eight days, retries failed
  downloads up to three times, and checkpoints each day in one transaction.
  Each hourly run works for up to 16 minutes before yielding.
- The Git index lives under `storage/crates-io-index`. The sparse index
  supplies versions, dependencies and yanks.
- There are no routes under `/api/v1/crates-io`; the data is only in the
  database.

## Configuration

Environment variables override the defaults. None is required.

| Variable | Default | Meaning |
|---|---|---|
| `CRATES_IO_ENABLED` | `true` | Enables the source |
| `CRATES_IO_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)` | User-Agent; must contain `mailto:` with an address |

## Limits and Policies

- **API:** at most 1 request per second, per the
  [crates.io data access policy](https://crates.io/data-access). Excessive use
  may be blocked.
- **User-Agent:** must identify the application. Contact information
  (website or email) is officially recommended, not required. Requiring a
  `mailto:` contact is a rule of this worker.
- **Preferred order for bulk access** per the policy: index, then crate files,
  then RSS, then the database dump, and only then the API.
- **Static files** (dump, archive, index, RSS, crate files) are served from the
  CDN and are not subject to the API limit.
- No registration or token is needed for read access.

## Sources

| Source | URL | Content | Freshness | Limit | Used today |
|---|---|---|---|---|---|
| Database dump | `https://static.crates.io/db-dump.tar.gz` (or `.zip`) | The complete public database as CSV: crates, versions, dependencies, owners, users, teams, categories, keywords, download totals, version downloads of the last 90 days | Daily | CDN | Yes |
| Download archive | `https://static.crates.io/archive/version-downloads/{YYYY-MM-DD}.csv` | Downloads per version per day (`version_id,downloads`), from 2014-11-11 until the day that leaves the dump's 90-day window | Daily | CDN | Yes |
| Sparse index | `https://index.crates.io/{path}`, see below | Per crate, one JSON line per version: dependencies, features, checksum, yank state | Live | CDN | Yes |
| Git index | `https://github.com/rust-lang/crates.io-index` | Same content as the sparse index; its commits record publishes, yanks and removals since the last squash | Live | Git | Yes |
| Git index archive | `https://github.com/rust-lang/crates.io-index-archive` | Supplies missing baseline commits from `snapshot-YYYY-MM-DD` branches | Per squash | Git | On demand |
| RSS: new versions | `https://static.crates.io/rss/updates.xml` | Versions of the last 60 minutes, at least the latest 100 | Live | CDN | No |
| RSS: new crates | `https://static.crates.io/rss/crates.xml` | Crates of the last 60 minutes, at least the latest 50 | Live | CDN | No |
| RSS: per crate | `https://static.crates.io/rss/crates/{crate}.xml` | Versions of one crate from the last 24 hours, at least 10 | Live | CDN | No |
| Crate files | `https://static.crates.io/crates/{crate}/{crate}-{version}.crate` | Source package, including `Cargo.toml` and README | Immutable | CDN | No |
| READMEs | `https://static.crates.io/readmes/{crate}/{crate}-{version}.html` | Rendered README per version | Immutable | CDN | No |
| API: recent updates | `https://crates.io/api/v1/crates?sort=recent-updates` | Crates ordered by last update | Live | 1 req/s | Yes |
| API: crate | `https://crates.io/api/v1/crates/{crate}` (`/owners`, `/downloads`) | Crate, versions, categories, keywords, owners, 90-day downloads | Live | 1 req/s | Yes |
| API: version | `https://crates.io/api/v1/crates/{crate}/{version}` (`/dependencies`) | One version and its dependencies | Live | 1 req/s | Yes |
| API: categories, summary | `https://crates.io/api/v1/categories`, `/summary` | Category tree, registry totals | Live | 1 req/s | Yes |

Sparse index paths use the lowercased crate name:

| Name length | Path | Example |
|---|---|---|
| 1 | `1/{name}` | `1/a` |
| 2 | `2/{name}` | `2/ab` |
| 3 | `3/{first char}/{name}` | `3/a/abc` |
| 4 or more | `{chars 1–2}/{chars 3–4}/{name}` | `se/rd/serde` |

## Specifics

- **The dump is complete at its snapshot.** It contains every public record the
  API returns.
- **Download history is split.** The dump and the API only cover the last
  90 days of downloads per version. Everything older is only in the download
  archive, one file per day since 2014-11-11. Single days are missing
  (2014-11-15). Recent files are a few MB, some older days are over 20 MB.
- **The API does not report deletions.** `recent-updates` lists changed crates,
  never removed ones. Removals show up as a 404 on the crate endpoint, in the
  Git index, or as a missing row in the next dump.
- **Yanks are not a crate update.** A yank does not reliably move its crate in
  `recent-updates`; the index records it immediately.
- **The Git index is squashed.** crates.io periodically replaces the history of
  `master` with a single commit. The previous history is kept as a
  `snapshot-YYYY-MM-DD` branch in `crates.io-index-archive`. `master` alone is
  therefore not a complete change log.
- **RSS is a window, not a log.** The global feeds cover the last 60 minutes,
  but at least the latest 50 crates or 100 versions. Whatever falls out of that
  window is not in the feed anymore.
- **The index has no owners and no crate metadata.** Description, homepage,
  repository, keywords, categories and owners are only in the API and the dump.
- **The sparse index is pull-by-crate.** It tells nothing about which crates
  changed; that comes from the Git index.
- **Dependencies of a version** need one API call per version, but are part of
  the index line of that version.
- **IDs are stable upstream.** `version_id` is the same in the dump, the API
  and the download archive. Crate IDs of crates created after the snapshot are
  only known from the next dump.

## Strategy

The mode is not configured. The code determines it from the state of the data:
whether a dump is imported, how far the archive reaches and how far the change
log lags behind.

### Change log cursor

The change log is the Git index in a local clone. Its cursor is a commit. When
the starting point is a time, such as the snapshot time T after a dump import,
the cursor is the last index commit at or before T.

Wherever the change log is read (catch-up after an import, regular operation,
backlog), the same rule applies:

1. The cursor commit is on `master`: read forward from it.
2. The cursor commit is gone from `master` after a squash: read the rest of its
   history from the matching `snapshot-YYYY-MM-DD` branch in
   `crates.io-index-archive`, then continue on `master`.
3. The history cannot be reconstructed: the next dump sets the baseline and the
   catch-up starts at its new T.

### Initialization

The database dump is the initialization. One import fills crates, versions,
dependencies, owners, taxonomy and the last 90 days of downloads. There is no
per-crate fetch phase. Directly after the import the catch-up from the
snapshot time T starts, following the change log cursor rule.

### Backfilling

The only gap after the dump is the download history before its 90-day window.
The archive is fetched backwards, from the day before the window down to
2014-11-11. It runs in parallel to everything else and is not throttled by the
API budget, because it is served by the CDN. Missing days are recorded and
skipped. The change log is not slowed down during backfilling.

### Regular operation

- **Change log:** the Git index, read forward from the cursor following the
  change log cursor rule.
- **Versions, dependencies, yanks:** from the sparse index line of each crate
  the change log names.
- **Owners and crate metadata:** `recent-updates`, then the crate endpoint for
  the changed crates only.
- **API** only for changed crates and for data the index lacks. No rotation
  over the whole catalog.
- **Downloads:** one new archive file per day; missing days are recorded and
  skipped.
- **Categories and registry totals:** hourly.

### Backlog

When regular operation was interrupted, the change log is caught up following
the change log cursor rule, at the full allowed pace, including 1 request per
second for API calls, until the source is current again.

### Data dump

The dump is imported every day and becomes the baseline at its snapshot time T.
Live writes are not merged into it; they are replaced, and the catch-up from T
repeats them where they are still current.

The importer streams into `crates_io_stage` in one PostgreSQL transaction.
The previous catalog and status stay readable during CSV loading, validation
and index creation. Downloads are partitioned by calendar month. The importer
keeps whole older partitions and copies the days preceding the window in its
first month. An advisory lock lets an in-flight archive day finish before this
copy; a new archive day yields without advancing its cursor.

At cutover the importer exchanges the catalog tables and attaches the new
months using validated date constraints. It resets the catch-up state and
publishes the new snapshot in the same commit. A lock wait exceeding two
seconds during cutover aborts the transaction; the queued job can retry.
Catalog tables change PostgreSQL object IDs. Avoid dependent views and
table-specific grants on these internal tables.

Because the cutover no longer blocks the change feed, a `DiscoverChanges` scan
captures the dump snapshot when it starts and re-checks it before saving each
page. If a cutover committed a newer snapshot in between, the scan discards the
page rather than restore the reset cursor, and the next scan resumes from the
new snapshot.

| Data | On re-import |
|---|---|
| Dump tables | Replaced by the snapshot T |
| `version_downloads` | Only the days inside the new dump's 90-day window are replaced; older rows stay |
| Archive cursor in `sync_state` | Stays |
| `api_responses`, `index_files`, `api_requests` | Stay; the dump does not contain them |
| `pending_crates`, change cursor | Reset to T (cursor: last index commit at or before T); the catch-up fills them again |

Crates are identified by their canonical name (lowercase, `-` and `_`
equivalent). Numeric IDs come from the dump; local negative IDs only bridge the
time until the next import.

### Configuration

No environment variable is required. Environment variables override the
config defaults.

| Variable | Default |
|---|---|
| `CRATES_IO_ENABLED` | `true` |
| `CRATES_IO_USER_AGENT` | `Datio Worker/1.0 (https://datio.one; mailto:worker@datio.one)` |

The `mailto:` address in the User-Agent is the contact address.

### Not collected

Crate files (`.crate`) and rendered READMEs are not collected. The source does
not provide REST routes; its result is the `crates_io` schema.

## Decisions and reasons

| Decision | Reason |
|---|---|
| The dump replaces initialization | It contains all data the API would deliver, in hours instead of months. |
| Daily dump as baseline, no merge | A merge of live writes and dump IDs is complex and error-prone; replaying the changes since T is simple and complete. |
| No API rotation over the catalog | A full pass over the catalog takes months at 1 request per second; the daily dump does it every night. |
| Download history from the archive, backwards and unthrottled | It is the only source for days older than 90 days, and it is not part of the API budget. |
| Git index as change log, with the archive repository | It records publishes, yanks and removals; with the snapshot branches it survives squashes. RSS is a short window, `recent-updates` misses yanks and removals. |
| Sparse index for versions and dependencies | One request per crate instead of one per version, and not part of the API budget. |
| Mode derived from data, not from the environment | An outage must switch to backlog by itself, not because someone edits `.env`. |
| Contact in the User-Agent | One variable instead of two; it is where crates.io looks for it. |
| No REST routes | The goal is a complete and current `crates_io` schema; serving it is not part of this source. |
| Crate files and READMEs not collected | Package contents are out of scope for registry metadata. |

## Next

Nothing planned.

## Known issues

Mistakes made so far, kept as lessons:

- **Phases ignored the dump.** The generic phase model (index, details,
  versions) was applied to a source whose dump already contains all three. The
  source then waited for API passes over data it already had.
- **Phases blocked the change feed.** Restricting the feed to the index and
  finalize phases made the data fall further behind the longer initialization
  took.
- **The archive ran in the wrong direction.** It fetched days that the dump
  already contained and never reached the history it exists for.
- **The mode was configured, not derived.** A manual setting cannot react to
  outages or to completed work.
- **The bulk sources were not researched first.** Index, Git history and RSS
  were unknown when the API strategy was designed.

## License

- **Code:** MIT
- **Data:** crates.io publishes no explicit license for its registry metadata.
  The contents of each crate are licensed by their authors, as declared in
  `versions.license`.
