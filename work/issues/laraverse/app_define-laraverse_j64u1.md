---
id: j64u1
title: Define Laraverse
type: feature
status: open
priority: 3
scope:
- laraverse/laraverse
affects:
- datio/datio-source-repositories
- datio/datio-source-github
- datio/datio-source-packagist
- datio/datio-source-crates-io
- datio/datio-source-go
- datio/datio-source-npm
- datio/datio-api
- datio/datio-core
parent: null
blocked_by: []
assignee:
github: null
---

# Define Laraverse

## Description

Laraverse is listed in the README as "Brand for Laravel package search". Beyond the brand name, the blueprint and a bare app skeleton, nothing is defined: no product concept, no data contract with Datio, no UI, no ranking, no MVP scope, no issues with primary scope `laraverse/laraverse`. Every Laraverse-adjacent decision so far lives in Datio issues as a side effect. This issue is the primary record for defining the product and tracks the path from idea to working MVP.

## Notes

- **Add Paraframe board.** Register a new Laraverse board in `design/boards.toml` and start the design surface there (search, package detail, author / organization profile, categories, comparison). Keep the admin-panel board untouched. UI decisions move from "offen" to board states (draft, variant, binding).
- **Define MVP.** Smallest useful product. Decide ecosystem coverage (PHP only vs. PHP + Rust + Go + npm), whether standalone repos (Flock, Herd, Lerd) are listed, the default view (search, curated, feed), the data contract to Datio (shared DB, Datio Rest, dedicated ETL), caching / freshness strategy, whether the Scorecard `Maintained` signal becomes a filter, a badge or both, and the ranking formula (weights of popularity, maintenance, freshness, Laravel-version fit). Record each decision here; derive child issues from it.
- **Create Laraverse dataset from sources.** Build the dataset Laraverse actually reads from, out of the Datio sources already collected (Packagist, crates.io, Go, npm, GitHub, soon deps.dev). Shape it for the MVP (search index, package detail payload, aggregates). This is a separate step from Datio's raw collection — Datio keeps the collected values, Laraverse owns the derived read model. Decide where the dataset lives (`laraverse` DB with a materialized view, a Datio Rest endpoint, a shared read schema) and how it refreshes.
- **Develop MVP.** Implement the MVP against the dataset and the binding Paraframe screens. Follow the laraverse blueprint (`laraverse.test`, port 8101, own DB). Use the version-matched Laravel Rust docs. Each implementation chunk becomes a child issue referencing this one as `parent`.

## Done when

- A Paraframe board for Laraverse exists, is registered in `design/boards.toml`, and holds at least one `binding` screen per MVP page.
- An MVP definition is recorded here with explicit decisions on ecosystem coverage, data contract, ranking, Scorecard usage, and freshness.
- A Laraverse dataset derived from Datio sources exists, refreshes on a defined cadence, and backs the MVP pages.
- The MVP is deployed at `laraverse.test`, searchable, and the primary Laraverse pages render against the dataset.
- Child issues exist for every follow-up discovered during these steps.
