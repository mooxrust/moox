---
impact: minor
---

A finished initialization is recorded in `sync_state.finalized_at`, so a changed package no longer returns the source to initializing. All requests of a run share one HTTP client, and `FetchPackages` handles 1,200 packages per run by default. An installation that sets `NPM_PACKUMENTS_PER_JOB` keeps its own value.
