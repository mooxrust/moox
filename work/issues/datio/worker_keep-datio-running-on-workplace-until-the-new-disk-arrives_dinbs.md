---
id: dinbs
title: Keep Datio running on Workplace until the new disk arrives
type: task
status: open
priority: 1
scope:
- datio/datio-worker
affects: []
parent: null
blocked_by: []
assignee: null
github: null
---

# Keep Datio running on Workplace until the new disk arrives

## Description

Datio runs on Workplace, the primary developer machine (M5), and its database grows on the internal disk. A 4 TB disk in the DAS is due on 2027-01-04. Until it is in use, Datio must keep running on Workplace, if possible without slowing down the imports.

Maintainer decision: the move to the Worker machine (`dwnjv`) waits until development has reached a suitable state. This issue only bridges the time until the new disk is in use.

## Current state

Measured on 2026-12-31 at about 03:10:

| Item | Value |
| --- | --- |
| Free space | 194 GB (79 % used) |
| Datio database | 409 GB: npm 245, crates.io 87, Go 42, Packagist 34, Repositories 1.4, GitHub 0.6 |
| Growth of all sources | about 8 GB per day, of which Go 6 GB |
| npm initialization | complete, so the largest growth is over |
| Go backfill | 9.1 of 68.5 million versions, about 2.9 million per day |

- **Forecast:** about 155 GB should still be free on 2027-01-04 without any action. The growth was measured over eight minutes, so it is an estimate.
- **If the disk is late:** Go needs about 170 GB more for its remaining versions, at 2.8 KB per version, over about three weeks. That would use up almost all free space. The bridge therefore holds for days, not until the Go backfill ends.
- **Unexplained:** more space is free than on 2026-12-29, although the database grew by about 66 GB. Something outside Datio released space. Do not rely on it.

## Options

None of these has been carried out. Every deletion needs the maintainer's approval first.

### Free space at once

| Option | Gain | Effect and risk |
| --- | --- | --- |
| Delete `target/debug` in the primary checkout | 73 GB | Build output only. The live worker uses `target/release`. Development servers build once from scratch at their next restart |
| Drop the database `datio_crates_verification_20261224` | 17 GB | Looks like an old crates.io copy for verification. Nothing in the repository refers to it, and it had no connections on 2026-12-29. Its owner is unknown, so confirm it first |
| Clear the Homebrew cache | 6 GB | Downloads are fetched again when needed |
| Delete `crates-io/db-dump.tar.gz` in the storage of `datio-worker` | 2.7 GB | Can be downloaded again. Not while an import is running |
| Move the crates.io backup of 2026-12-25 to another disk | 2.9 GB | Move it, do not delete it |
| Remove `node_modules` of generated apps that are not in use | about 0.2 GB per app | Reinstalled when needed |

### Slow the growth

| Option | Gain | Effect and risk |
| --- | --- | --- |
| Lower `GO_VERSIONS_PER_JOB` from 2,000 to 320 and restart the worker | about 5 GB per day | The Go backfill takes about 130 instead of 21 days. It continues where it stopped, so this can be undone at any time |
| Pause the `go` queue | about 6 GB per day | No Go updates during the pause |
| Run a plain `VACUUM` on `go_registry.versions` and `packagist.dependencies` | reuses the space of about 13 million dead rows | Does not block the imports and returns no space to the disk, but new rows fill the gaps first. Adds disk load while it runs |

### Not suitable as a quick measure

- **`VACUUM FULL`, `CLUSTER` or rewriting tables:** needs a second copy of the table at first and blocks the imports.
- **Changing the TOAST compression:** only affects new rows unless the table is rewritten. The large columns are already compressed with `pglz`, so the gain has to be measured before it is planned in `dwnjv`.
- **Dropping indexes:** `versions_by_module` (Go) and `npm_versions_by_package` use 3 GB each, but both are in use. Removing them needs a check of the queries.
- **Removing old crates.io download partitions:** all months use 73 GB, those before 2024 use 15 GB. They are collected data and must be kept, so they can only move to another disk.

## Recommended order

1. Change nothing while more than 100 GB are free.
2. Below 100 GB, or if the disk is late: delete `target/debug` after approval.
3. Below 60 GB: also drop the verification database, once its owner has confirmed, and clear the Homebrew cache.
4. Below 40 GB: lower `GO_VERSIONS_PER_JOB` to 320.
5. Below 20 GB: stop the queue worker and scheduler of `datio-worker`. Postgres must not run out of disk space.

## When the disk arrives

- Decide what moves to it: the whole Postgres data directory, or a tablespace for the large npm and crates.io tables. A tablespace makes the database depend on both disks.
- Test the speed and the behaviour after a restart and after the DAS was disconnected, before the database depends on it.
- Take a backup before the move and plan a short stop of the worker.

## Out of scope

- The move to the Worker machine, retention and long-term compression: `dwnjv`
- An automatic warning about low disk space. Nothing warns today, so check the free space daily until the disk is in use

## Done when

- Datio runs on Workplace without a disk-space stop until the new disk is in use.
- The maintainer has decided on each deletion, and carried out measures are recorded here with the space they freed.
- The large Datio data is on the new disk, and the imports run from there.
