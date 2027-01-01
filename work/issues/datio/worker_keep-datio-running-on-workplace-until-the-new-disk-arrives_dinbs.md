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

## State since 2027-01-01

The new disk arrived early and failed within hours. Datio runs on the internal disk again until the SSD has been replaced.

- **Move:** the database was copied to the external disk and verified against checksums and row counts. Datio ran there from 03:42, in its own Postgres 18 instance on port 5433.
- **Failure:** from 08:54 the SSD reported thousands of read and write errors (`Hardware Error 04/44/00`, `Medium Error 03/11/00`), and Postgres stopped with an input/output error. At 10:00 the disk disconnected. The machine had not been asleep.
- **Diagnosis:** after a power cycle and in another bay of the enclosure, the same block (LBA `0x113980`) stays unreadable, and macOS cannot mount the volume. This points to the SSD. The enclosure is not fully ruled out, and SMART values could not be read.
- **Missed warning:** the disk had reported "not ready" 15 times between 01:02 and 02:46, while the copy was made and checked. The system log was not watched at that time.
- **Way back:** at 14:10 Datio was switched to the internal database, which had been kept unchanged and read-only since 03:42. The imports from 03:42 to 08:54 are lost there and are fetched again.
- **Autostart:** the launchd agent `com.moox.postgres.datio` is disabled, so that nothing starts on a faulty disk.

## Next attempt with the replacement

1. Erase the faulty SSD before it is returned. It holds unencrypted copies of all local databases. This needs the maintainer's approval.
2. Test the replacement in the same enclosure before any data goes onto it: write the whole disk, read it back and compare. Errors with a second SSD would point to the enclosure.
3. Copy and verify the database again, and watch the system log for disk errors during the copy and the first days.
4. Keep `wal_sync_method = fsync_writethrough`, because the macOS default does not force the drive to empty its write cache.
5. Expect a slower disk. The first one read about 200 to 250 MB/s in the small blocks Datio needs, with `io_workers = 16` and `effective_io_concurrency = 128`. The status collectors are the real load, see `p65c7`.

The internal disk had 192 GB free on 2027-01-01. At about 8 GB per day that lasts for about three weeks.

## Before the internal database is deleted

Deleting it frees about 410 GB on the internal disk. It needs the maintainer's explicit approval, after all of these:

- [ ] Datio has run on the replacement disk for several days without database or disk errors.
- [ ] The instance and the worker came back by themselves after a restart of the machine.
- [ ] `pg_amcheck` reports no damage in the tables and indexes.
- [ ] A backup on another disk exists, or the maintainer accepts that there is only one copy.

## Later: connect the disk to the Worker machine

1. Stop the Datio worker and scheduler, then the Postgres agent. Check that `pg_controldata` reports `shut down`, and eject the disk.
2. Start the same data directory with Postgres 18 for Apple silicon on the Worker machine. Never run it on two machines at once.
3. Compare the macOS versions. A different text sorting requires rebuilding the text indexes, so check them with `pg_amcheck` first.
4. Set up `datio-worker` there as described in `dwnjv`.

## Space on the internal disk before the move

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

None of these has been carried out. They are only needed if the internal disk runs short before the replacement is in use. Every deletion needs the maintainer's approval first.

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

## Out of scope

- The move to the Worker machine, retention and long-term compression: `dwnjv`
- An automatic warning about low disk space

## Done when

- [ ] The Datio data is on a tested replacement disk, and the imports run from there.
- [ ] The checks above are complete, and the maintainer has decided on deleting the internal database.
- [ ] Carried out deletions are recorded here with the space they freed.
