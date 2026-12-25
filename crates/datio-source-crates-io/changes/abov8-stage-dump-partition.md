---
impact: major
---

The daily crates.io dump is now imported into a staging schema and swapped in
with a short atomic cutover, instead of truncating and reloading the live
catalog under a long lock. `version_downloads` is partitioned by month, so the
rolling download window is replaced by exchanging whole partitions while older
history and the archive cursor are kept. Status collection and refresh jobs
stay responsive during the import.

Affected contract: the `crates_io.version_downloads` table becomes range
partitioned by `date`, and the daily import replaces catalog tables by object
swap rather than in place.

Required action: run the one-time migration
`2026_12_25_000000_partition_crates_io_downloads` with the dump importer and
archive writer stopped, after a backup. It copies every download row and builds
a new primary key before dropping the original table in the same transaction,
so provision space for both copies, the index build and WAL. The importer needs
schema-creation and table-ownership privileges. Avoid views or table-specific
grants that depend on the internal catalog tables, whose object IDs change on
each import.
