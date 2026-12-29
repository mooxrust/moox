---
impact: minor
---

`FetchManifests` chooses its versions through the partial index `versions_queue` instead of reading the whole table, takes tagged versions before pseudo-versions, and handles 2,000 versions per run by default. All requests of a run share one HTTP client. A finished initialization is recorded in `sync_state.finalized_at`, so a new module no longer returns the source to initializing.

Run the new migration before starting the new version. It builds an index over the pending versions, which blocks writes to `go_registry.versions` for minutes on a large table. To avoid that, create `versions_queue` beforehand with `CREATE INDEX CONCURRENTLY`. An installation that sets `GO_VERSIONS_PER_JOB` keeps its own value.
