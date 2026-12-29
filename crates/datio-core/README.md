# Datio Core

Shared identity, source catalog and persisted observations for every Datio
platform. Core does not depend on source implementations, query their schemas
from HTTP, or contain a hardcoded list of sources.

## Identity

ENV feeds the typed `Settings` configuration:

| Variable | Meaning |
|---|---|
| `DATIO_PLATFORM_ID` | Required, persistent, non-nil UUID |
| `DATIO_PLATFORM_NAME` | Human-readable platform name |
| `DATIO_PLATFORM_ROLES` | Comma-separated `worker`, `central`, `api`, `web`; roles may be combined |
| `DATIO_CORE_TOKEN` | Bearer token for the Core ping |
| `DATIO_STATUS_STALE_SECONDS` | Observation freshness budget, default 900 |

Installed providers register supported roles. Source providers register the
worker role; the other Datio blueprints register their platform role explicitly.
An unsupported or duplicate configured role prevents boot. Configuration chooses
what a platform does; registration declares what its composition supports.

`just generate` creates a random platform UUID once when the blueprint contains
an empty `DATIO_PLATFORM_ID`. It preserves existing IDs and other ENV values.
An installed platform supplies its own persistent UUID through ENV; do not clone
an existing installation's identity.

## Core API

`GET /api/datio/core` returns only `id`, `name`, `roles`, `activity`, `status`
and `observed_at`. It reads the small local status table, not source catalogs.
Activity is `idle`, `syncing`, `paused` or `unknown`. Status is `ok`, `degraded`,
`unknown` or `unavailable`. `observed_at` is the latest actual observation, not
the current response time. Database failures produce an unavailable identity,
not fabricated source progress.

A configured `DATIO_CORE_TOKEN` requires a matching Bearer token in every
environment. Without a token, the ping is available only in local/testing;
other environments reject it with 503. It never returns tokens or credentials.
This does not replace the repository's still-open dashboard authentication
work; see `STATUS.md`.

## Source ownership and registration

Each source provider calls `register_source(config, SourceDriver { ... })` from
its configuration hook. A driver supplies a versioned `SourceDefinition`, an
enabled predicate and an asynchronous observation collector. Definition and
collection code remain inside that source's crate.

Core owns the shared contracts, validation, storage, registration, scheduling and
read API. A definition can also be imported without any installed implementation:

```sh
laravel datio:sources:import /path/to/source-definitions.json
```

The file is a JSON array of `SourceDefinition` objects. Import is transactional,
does not install code and does not start execution. Source UUIDs are global and
stable; the `key` is globally unique. A newer definition revision replaces an
older one, never the reverse. Old implementation code refuses to collect against
a newer stored definition revision.

## Stored data

Every Datio source stores all data it receives, always. A source may add columns
for the fields it needs, but it also keeps the rest of the response, including
fields it does not know yet. Only bytes that Postgres cannot store, such as NUL,
are removed. Credentials are never part of stored data.

Before a source makes another request, it uses what a response it already
fetched contains.

## Tables

All Datio platforms migrate the same `datio` schema:

| Table | Contents |
|---|---|
| `sources` | ID, key, name, description, homepage, operator, implementation, definition version, revision, access, licenses, rate limits, configuration, creation/update timestamps |
| `source_statuses` | One observation per source/platform pair: enabled, observed definition revision, mode, phase, health, observation time, last work success/error and collection health |
| `source_metrics` | Named nullable values with unit, exact/estimated accuracy and observation time |
| `source_progress` | Named work goals with mode, state, unit, run identity, completed/total units, percentage, measured rate, ETA and observation time |
| `source_statistics` | Hourly overview values with label, unit, exact/estimated accuracy and calculation time |

Access endpoints and authentication requirements, license scopes and rate limits
have typed, versioned JSON structures. Unknown licensing is not an implicit
license. An empty rate-limit list means no limits have been declared, not
unlimited access. Rate limits can express request windows, concurrency-only
policies, or both. Configuration contains no credentials: use local credential
references; common plaintext credential keys are rejected.

Modes are shared with `datio-sync`: `initializing`, `backfilling`, `normal`,
`backlog`, `datadump`, `paused`, `disabled`, `unknown`. Phase uses its shared phase
enum. Health is `ok`, `degraded`, `failed`, `unknown`. Progress state is `pending`,
`running`, `paused`, `completed`, `unknown`. Units are `records`, `days`, `bytes`,
`seconds`. Accuracy is `exact` or `estimated`.

Shared metric keys include `records_total`, `versions_total`,
`details_complete`, `details_pending`, `dependencies_total`; sources may add
domain-specific keys using the same value/unit/accuracy contract.

## Collection

Workers register definitions and dispatch one `CollectSource` job per source
every five minutes. Jobs use the `datio-status` queue, are unique per platform
and source, and reject execution on another platform. Put this queue before bulk
queues to avoid observation starvation. Local worker ticks and the production
scheduler use the same dispatch function.

Collectors run outside HTTP with a four-minute budget. A separate collector
pool has at most two connections, a 30-second acquisition limit and a 120-second
SQL statement limit. Test applications retain their isolated test transaction.
Current adapters reconcile counts in background; Go also uses its existing
transaction-maintained catalog counters. This is not a new general execution
engine or a port of Connect/Transform.

```sh
laravel datio:sources:register
laravel datio:status:dispatch
laravel datio:status:refresh
laravel datio:status:refresh crates-io
```

Successful observations replace status, metrics and progress atomically.
Older concurrent attempts cannot overwrite newer attempts. A failed collection
preserves the last good observation and writes separate collection-error fields;
it does not rewrite source sync health. Disabled sources produce a disabled
observation without querying their catalogs. The source-owned collectors also
report the last failed source job. Health follows repeated failures, not single
ones: it takes two failures in the same queue within fifteen minutes, with
nothing successful since the later one, before a source counts as degraded. A
source that runs hundreds of jobs a minute drops one to a lagging mirror or a
truncated response without being impaired. Historical errors retain their
timestamp in either case, so a single failure stays readable in `last_error_at`
without colouring the source.

Two consequences are deliberate. A source whose jobs are few and large shows a
real outage only with its second failure, which may be an hour later; for those
sources the failed jobs themselves are the faster signal. And "nothing
successful since" means each source's own leading run — `last_success_at`, which
every collector fills from its own catalog, not from the job queue.

Percentages require known completed and total units. ETAs require positive
measured progress between two successful observations of the same running goal,
unit and run identity. Reset/stalled work has no invented rate or ETA. Completed
goals have zero remaining time. Continuous work and unknown totals retain NULL
percentages/ETAs. npm's unimplemented historical download backfill remains
explicitly unknown.

## Statistics

One `CalculateStatistics` job per platform runs every hour on the `datio-status`
queue and calculates an overview for all enabled sources:

| Key | Meaning | Accuracy |
|---|---|---|
| `packages_total` or `repositories_total` | `records_total` of the last status observation, under the label of the source, such as Crates or Modules | exact |
| `rows_total` | Rows in all tables of the source's schema | estimated |
| `bytes_total` | Tables, indexes and TOAST data of the schema | exact |

A source declares only its schema and label through `Statistics::packages` or
`Statistics::repositories` in its `SourceDriver`. Core reads rows and size from
the Postgres catalog, not from the tables, so the cost does not grow with the
data. Each partition is counted, its parent is not. Rows are the estimate that
`ANALYZE` and autovacuum maintain. Files outside the database, such as downloaded
archives, are not included.

A failure keeps the last values, sets `statistics_error_at` and
`statistics_error_message` on the source status and does not stop other sources.
It does not change the health of the source. After an installation the values
appear with the first hourly run, or at once with:

```sh
laravel datio:statistics:refresh
```

## Read API and temporary UI

- `GET /api/sources`: platform observation, stored source observations and
  hourly statistics.
- `GET /api/sources/{key}`: the same stored representation for one definition.
- `GET /api/status`, `GET /api/queues`: small queue summaries.

Workers/API/Web filter observations to their own platform. Central can read all
stored platform observations. Definitions without observations remain visible
with NULL status; HTTP never triggers collection. Each row has an explicit
staleness flag. Last-good values stay visible during collection failures.

Core currently hosts `datio-webshell` and `datio-worker` only for the worker
role. This UI is provisional and will be replaced by the shared components and
layouts. Its adapter consumes the persisted contract; there are no planned,
hardcoded sources or fixed per-minute ETA assumptions.

Install `DatioCoreProvider` on every Datio platform and run its migrations.
Test application builders additionally call `.with_config(datio_core::testing)`
so `refresh_database()` includes the `datio` schema in its isolated search path.
Core can be tested without any source-crate dependencies.

Central assignment/transport, a generic connector execution engine and the
Connect/Transform port remain separate work, not implicit side effects of
registering a catalog entry.
