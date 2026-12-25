---
impact: patch
---

The crates.io dump is now imported daily at 03:00 UTC, after crates.io publishes
it shortly past 02:00 UTC. Previously the scheduler imported at midnight UTC and
the local worker 24 hours after its previous dispatch, so both usually fetched
the previous day's dump. The catalog then went live about a day old, and the
catch-up had to replay a full day of changes through the rate-limited API. The
local worker still imports immediately when no snapshot exists, and skips a day
whose dump it already has.
