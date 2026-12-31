---
id: dwnjv
title: Move Datio to the Worker machine and reclaim space
type: task
status: open
priority: 3
scope:
- datio/datio-worker
affects:
- datio/datio-source-packagist
- datio/datio-source-crates-io
- datio/datio-source-npm
- datio/datio-source-go
- datio/datio-source-github
- datio/datio-source-repositories
- datio/datio-core
- repo/xtask
parent: null
blocked_by: []
assignee:
github: null
---

# Move Datio to the Worker machine and reclaim space

## Description

Datio currently runs on the primary developer machine and is close to a disk-space ceiling. Measured on 2026-12-29: the worker database holds 320 GB, the data partition has 220 GB free (76 % used). npm is at 51 % of its initialization and will add roughly 160 GB in the next three days per the dashboard ETA. After that peak plus the pending GitHub first-pass, deps.dev, README and package.json fetches, the realistic free-space floor on the current machine is around 35 GB. That is not a sustainable base for the long tail of refresh traffic and `*_responses` retention.

The primary fix is to move Datio to the Worker machine, an M1 Mac with ~24 TB of disk. Everything else listed here is a secondary efficiency gain that is still worth doing while we are at it; none of it is a substitute for the move.

**Timing (maintainer decision, 2026-12-31):** the move waits until development has reached a suitable state. Until then Datio stays on Workplace, see `dinbs`.

## Primary: move Datio to the Worker machine

- Move the Postgres database and any persistent files (dumps, index cache, raw responses) to the Worker machine.
- Keep `datio-worker` as the deployed runtime there: `laravel dev` plus its queue worker, scheduler and Vite, served under its own host.
- Confirm the Worker machine's Postgres version matches or is newer than the current one, and migrate with a dump/restore (or physical replication) rather than file copy across machine architectures.
- Preserve the `datio` schema, every `*_responses` table and the full history. The move is a relocation, not a reset.
- Re-point any dependent app (future Datio Rest consumers, Laraverse dataset builds) to the Worker's Postgres.
- Decide how the developer machine still accesses the Worker: Herd remote, SSH tunnel to Postgres, or a read-replica back to the dev machine for local queries.
- Record the final host name, port, credentials path and backup target in the `datio-worker` README.

## Secondary: reclaim space while the move is prepared

These measures stand on their own and reduce long-term cost on the Worker machine too. Execute them regardless of when the move happens.

1. **Retention policy for `*_responses`-style tables** (at least `github.responses`, any `*.api_responses` tables, and the equivalent in other sources that keep whole responses). The `datio-source-github` README projects ~4 GB per month; the current "keep every answer" rule scales linearly with API calls times response size. Decide a retention window (for example: keep the last 90 days in full, keep one sampled response per repo per month beyond that for audit, delete the rest). Run the prune as a scheduled job.
2. **TOAST compression** for the large jsonb columns. The biggest single consumer is `npm_registry.versions.metadata` (41 GB data today). `ALTER TABLE ... ALTER COLUMN metadata SET STORAGE EXTENDED` plus `SET (toast_compression = 'lz4')` on a modern Postgres should save 30–50 % with no code change. Measure before and after on a sample subset. Apply to `packagist.versions.data`, `github.repositories.data`, `go_registry.versions.dependencies` jsonb and any equivalent columns.
3. **Avoid heavyweight GIN indexes on huge jsonb** unless they are strictly needed. A GIN on `npm_registry.versions.metadata` (57 M rows) would cost tens of GB by itself. Prefer targeted expression indexes on specific jsonb paths (for example `metadata->'dependencies'` keys) over full-document GIN.
4. **Archive cold `crates_io.downloads_YYYYMM` partitions.** The schema has one monthly partition per month back to 2014-11, many of which are rarely queried. Move partitions older than, for example, 36 months to a separate archive tablespace, or export them to Parquet and detach, keeping only recent months hot.
5. **Monitor growth daily.** Add a small scheduled job that records `pg_database_size`, per-schema sizes and per-table sizes to a history table, so a slope is visible rather than only a snapshot.

## Non-goals

- Changing what any source collects. The move preserves the "store every answer" rule.
- Switching Postgres major versions as part of the move. Match what Datio runs today; upgrade separately.
- Setting up external backup, offsite replication or BigQuery-style cold storage. Record as a follow-up if needed.

## Open questions

- Which developer-facing access pattern is primary after the move: Herd Remote, SSH tunnel, direct Postgres over VPN, or a read replica back to the dev machine?
- Exact Worker machine specs (CPU, RAM, Postgres version, disk layout on the 24 TB volume) and whether the volume is a single filesystem or needs tablespace splits.
- Backup target for the Worker's Postgres data.
- Whether the compression and partition-archive work is done before or after the move. Doing it before shrinks the dump to transfer; doing it after is simpler but transfers more.

## Done when

- Datio Postgres runs on the Worker machine and is the source of truth; the developer-machine copy is retired or clearly marked as a decommissioned replica.
- The move preserves all schemas, including every `*_responses` table and historical data.
- A documented access path exists from the developer machine (and from any future consumer) to the Worker's Postgres, recorded in the `datio-worker` README.
- A retention policy for `*_responses`-style tables is defined and runs on schedule.
- TOAST compression is enabled on the large jsonb columns (`npm_registry.versions.metadata`, `packagist.versions.data`, `github.repositories.data` and equivalents) with measured before/after sizes recorded.
- Cold `crates_io.downloads_YYYYMM` partitions are archived or detached per the chosen cut-off.
- A daily growth-monitoring job records database, schema and top-table sizes to a history table.
- The dashboard's freshness and queues keep running against the moved database without regression.
