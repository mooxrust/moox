---
id: qhbs1
title: Persist Laravel membership across sources
type: feature
status: open
priority: 2
scope:
- datio/datio-source-packagist
- datio/datio-source-crates-io
- datio/datio-source-go
affects:
- datio/datio-source-repositories
- datio/datio-source-github
- datio/datio-source-npm
- datio/datio-worker
- datio/datio-core
- laraverse/laraverse
parent: tw2gi
blocked_by: []
assignee:
github: null
---

# Persist Laravel membership across sources

## Description

Today only Packagist decides Laravel membership, and only as a priority filter in `HarvestLaravelRepositories` (`crates/datio-source-packagist/src/jobs.rs:505`). The decision is boolean, recomputed every day over every package, not persisted, and does not extend to crates.io or Go. Laraverse and later ranking need a persistent, sharp classification per source: which package, crate or module actually belongs to Laravel, and in what sense.

Laraverse is the primary consumer. The classification runs on data we already store, so compute cost is secondary. Accuracy and nuance come first.

A separate issue will cover npm later: npm's ecosystem view goes the other direction (from Laravel packages that consume npm packages), which is a different problem. Mentioned here so nobody treats the approach below as the npm plan.

## Scope

Three sources in this issue: Packagist, crates.io, Go. For each, add a persisted `laravel_kind` (or equivalent set of columns) to the package / crate / module level.

Classification must distinguish at least:

1. **Direct Laravel dependent** — depends on the core framework crate / package / module.
   - PHP: `laravel/framework`, `laravel/lumen-framework`, or any `illuminate/*`.
   - Rust: `laravel-rust` or any `laravel-rust-*` first-party crate.
   - Go: `github.com/goravel/framework` (and the matching set of `github.com/goravel/*` first-party modules).
2. **Indirect Laravel dependent** — reached through the transitive dependency graph (for example a Filament plugin depends on Filament, which depends on Laravel). Walk the full dep tree, bounded, with cycle protection.
3. **Laravel-adjacent by metadata** — no dependency edge, but name, keywords or README make Laravel the clear subject. Examples: tooling like Flock, Herd and Lerd whose main use case is Laravel, but which are not implemented on top of it.
4. **Name collision / third-party clone** — a package whose name suggests Laravel but is unrelated. Example: the `laravel` crate on crates.io that predates Laravel Rust and has nothing to do with it. Must be identifiable so it is not mistaken for the real thing.
5. **Not Laravel** — the default.

The classifier is one component per source. It writes stable columns on the source's own package table, keyed by that source's ID. Reclassification is a dedicated job (daily or on demand), separate from the data fetch. Laraverse reads the stored kind; it does not recompute.

Signals in priority order:

1. Direct dependency on the core framework set.
2. Indirect dependency, walked through each source's existing `dependencies` relation. Record the depth and the first-party path that made the edge match.
3. Name match against known patterns (`*laravel*`, `*goravel*`, etc.), plus the Laravel-Rust first-party pattern.
4. Keyword match (`laravel`, `goravel`, `laravel-rust` where that source has keywords).
5. README scan for strong Laravel signals (concrete artefact mentions, not just the word). Store the matched signal.
6. Explicit name-collision list for the few known cases (the old `laravel` crate, any cousin).

Collisions beat weaker signals: a crate on the explicit collision list is `third-party-clone` even if the name matches.

## Why this is P2

Laraverse ranks and lists Laravel packages across three (later four) ecosystems. Without a persistent, nuanced membership value it cannot answer "is this package Laravel?" consistently, cannot show the dep path that justifies the answer, and cannot separate real Laravel work from name-collisions and from tools that live next to Laravel.

## Data available today

| Source | Tables / columns usable now |
| --- | --- |
| Packagist | `packagist.packages.name`, `packagist.versions`, `packagist.dependencies` (`name`, `requirement`, `type`), `packagist.keywords` + `version_keyword`. README is not fetched. |
| crates.io | `crates_io.crates.name`, `crates_io.versions`, `crates_io.dependencies` (`crate_id`, `req`, `kind`), `crates_io.versions.keywords`, `crates_io.versions.description`. README is not fetched. |
| Go | `go_registry.modules.path`, `go_registry.versions.dependencies` jsonb (`path`, `version`, `indirect`), `go_registry.versions.go_mod`. README is not fetched. |

Dependency counts already observed:

- Packagist: `laravel/framework` 359,579, `illuminate/support` 641,210, `laravel/lumen-framework` 25,845.
- crates.io: `laravel-rust` 5,060 dependent versions, plus ~100 `laravel-rust-*` first-party crates.
- Go: `github.com/goravel/framework` 412 direct dependents plus the `goravel/*` family.

READMEs are not in any schema today. The README scan step requires fetching them from the registries (Packagist and crates.io publish them on package detail) or from the GitHub repo once it is fetched. Resolve that as part of this issue: new source job vs. piggy-back on the GitHub fetch we already do.

## Open questions

- Terminology: use a unified name (`laravel-go` in internal columns, `goravel` as display label) so reports across sources use one key, or keep the ecosystem's native label? Decision affects schema naming.
- Sub-crate / sub-module threshold: does a crate that depends only on `laravel-rust-cache` (without `laravel-rust` itself) count as direct Laravel? Same for a Go module that uses `goravel/gin` without `goravel/framework`. Default: yes, both count as direct — the first-party set is the trigger.
- How deep the transitive walk goes before it is considered noise. Default: no fixed depth; walk until the whole component is reached, with cycle protection, and record the depth so a consumer can cut off.
- Where the README comes from. Either a new fetch job per source (Packagist exposes the README; crates.io returns it through the API; Go needs a separate retrieval), or reuse the GitHub fetch where it exists.
- Explicit collision list source of truth: a text file in `datio-core` or per-source YAML. Needs to stay small and human-curated.

## Done when

- Each of `packagist.packages`, `crates_io.crates` and `go_registry.modules` has persisted classification columns, including kind, confidence/depth, and the matched signal.
- A dedicated reclassification job per source rebuilds the columns, runs on a schedule, and can be triggered on demand.
- The existing `HarvestLaravelRepositories` priority path reads the persisted value instead of recomputing.
- Direct, indirect, name-adjacent, keyword-adjacent, README-adjacent and third-party-clone cases each have test coverage with real examples from the data.
- The explicit collision list exists and includes at least the pre-Laravel-Rust `laravel` crate and any equivalent cousin we find.
- READMEs are available to the classifier for Packagist, crates.io and Go. The source (new fetch vs. piggy-back on GitHub) is recorded in the component README.
- Laraverse consumes the stored kind for its listings and no longer runs its own membership logic for these three sources.
- npm classification is recorded as a follow-up issue in `laraverse/*` or `datio/datio-source-npm`, not solved here.
