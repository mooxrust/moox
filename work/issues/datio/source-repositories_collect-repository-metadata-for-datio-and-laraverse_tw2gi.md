---
id: tw2gi
title: Collect repository metadata for Datio and Laraverse
type: feature
status: active
priority: 2
scope:
- datio/datio-source-repositories
- datio/datio-source-github
affects:
- datio/datio-source-packagist
- datio/datio-source-crates-io
- datio/datio-source-npm
- datio/datio-source-go
- datio/datio-worker
- datio/datio-core
- laraverse/laraverse
- repo/rust
parent: null
blocked_by: []
assignee: alf_grok_datio_repo-metadata
github: null
---

# Collect repository metadata for Datio and Laraverse

## Description

Datio and Laraverse need repository metadata so packages, crates, modules and apps can later be sorted by maintenance, state of development and popularity. This issue collects those raw values. It does not compute scores.

The work is a blocker for Datio and Laraverse, not for Moox. The scopes `datio/datio-source-repositories` and `datio/datio-source-github` are registered in [`work/scopes.md`](../../scopes.md).

The earlier worker plan treated GitHub as the first source that cannot be mirrored completely. Coverage should start from repositories already referenced by packages. That plan also expected a dozen workers and several hundred sources, with crates cut so a source can move to another worker without touching other sources. The GitHub plan was never turned into an issue. There is no `datio-source-repositories` or `datio-source-github` crate, schema or collector today.

## Goals

Coverage is staged. Later stages stay in this issue until they are split.

1. Cover Packagist, crates.io and Go modules that belong to the Laravel ecosystem. Identifying that membership reliably is open. It may be a chicken-and-egg problem, because membership depends on knowing the dependencies.
2. Cover npm for the Laravel ecosystem. That includes React, Vue and Svelte through Inertia, and possibly other packages. The same chicken-and-egg problem applies: `package.json` has to be read.
3. Cover the whole PHP and Rust ecosystems.
4. Discover packages, crates, modules and apps that are not in the registries. Examples named so far are projects such as Lerd or Flock that concern Laravel, have no package dependency, and may not appear in the four current sources.
5. Leave room for further ecosystems. Datio is meant to cover more than PHP, Rust, Go and JavaScript later.

Like the other sources, the first implementation stores fetched data. It does not calculate maintenance, development or popularity scores.

## What the current sources already store

These fields are repository references or Packagist-provided GitHub counters. They are not a repository source.

| Source | Already stored |
| --- | --- |
| Packagist | `repository`, `github_stars`, `github_watchers`, `github_forks`, `github_open_issues` |
| crates.io | `repository` on crate and version |
| npm | `repository` in the packument JSON |
| Go | origin URL, commit and ref from `.info` |

Laraverse today calls `https://api.github.com/repos/{owner}/{repo}` and the GitHub Search API directly.

## Sources

Checked on 2026-12-27. Licences below are the published data or API terms, not legal advice. Rate limits can change; confirm them again before implementation.

| Source | What it can supply | Coverage | Licence and terms | Rate limit |
| --- | --- | --- | --- | --- |
| GitHub REST API | Repo record: stars, forks, watchers, open issues, `pushed_at`, language, licence, archived. Separate calls for releases, contributors, commits, issues, pull requests | Any public GitHub repo | [API Terms](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service#api-terms): no token sharing to exceed limits; no spam or sale of personal data. [Acceptable Use](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies): no excessive automated bulk activity; research use of public non-personal information only if resulting publications are open access; archivists may use public information for archival purposes | Authenticated REST 5,000 requests/hour. Unauthenticated 60/hour. Search 30 requests/minute authenticated, 10 unauthenticated, max 1,000 results. Secondary limits include 100 concurrent requests |
| GitHub GraphQL API | Same repo fields, more nested data in one query | Any public GitHub repo | Same GitHub API Terms | 5,000 points/hour per user. Query cost depends on requested fields |
| GitHub Search API | Discover repositories and projects that are not reached through package dependencies | Search index, not a full catalog | Same GitHub API Terms | 30 requests/minute authenticated. Query max 256 characters and five boolean operators. At most 1,000 results per query |
| GitHub Events API | Recent public events | Last 30 days, at most 300 events, latency 30 seconds to 6 hours | Same GitHub API Terms | Core REST limit. Honour `ETag` and `X-Poll-Interval` |
| ecosyste.ms Repos | Stars, forks, subscribers, open issues, `pushed_at`, archived, tags, licence, topics, scorecard excerpt | About 356 million GitHub repos, plus GitLab, Bitbucket and other hosts | Data [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Code AGPL-3. Commercial use of the data needs a less restrictive licence from ecosyste.ms | **2026-12-29: now paid.** Live calls to `repos.ecosyste.ms` returned HTTP 402 Payment Required, both with and without a polite `mailto=` User-Agent. The 15,000/hour polite pool observed on 2026-12-27 is gone. Not usable without a paid plan |
| ecosyste.ms Commits | Total commits and committers, bots, DDS, past-year counts | About 8.98 million repositories | CC BY-SA 4.0 | Same ecosyste.ms pool, same 402 as of 2026-12-29 |
| ecosyste.ms Issues | Issue and pull-request counts, close times, maintainers | About 18.7 million repositories | CC BY-SA 4.0 | Same ecosyste.ms pool, same 402 as of 2026-12-29 |
| ecosyste.ms open data dumps | PostgreSQL exports of repos, commits and issues | Latest published repo dump is 2023-08-30; commits and issues dumps are 2023-08-23 | CC BY-SA 4.0 | Download, no API quota. Too old as a current catalog |
| deps.dev / Google Open Source Insights | Confirmed live on 2026-12-29 against `laravel/framework`: `starsCount`, `forksCount`, `openIssuesCount`, `license` (SPDX), `description`, `homepage`, and the full OpenSSF Scorecard embedded (14 checks, overall score). Missing versus our GitHub fetch: `pushed_at`, `archived`, `disabled`, `fork`, `topics`, `language`, `default_branch`, owner identity, watchers / subscribers / network counts, and the `has_*` booleans | GitHub, GitLab and Bitbucket projects that belong to a package known to deps.dev. Package systems include Cargo, Go and npm | API under [Google API Terms](https://docs.deps.dev/api/v3/). Caching allowed. Generated data CC BY 4.0. Package data stays under upstream terms | No published numeric cap. HTTP 429 when overloaded. Batch methods max 5,000 items |
| deps.dev BigQuery `deps_dev_v1` | `Projects` table with stars, forks, issues, licences | Same package-linked projects | Same as deps.dev. BigQuery query cost applies | Google Cloud / BigQuery quotas |
| Google BigQuery `github_repos` | Files, contents, commits, languages, licences of open-source licensed GitHub repos | About 2.9 million repos. Dataset description last data update 2022-11-27 | Google Cloud Public Dataset Program. Query cost after the free tier | BigQuery quotas. Not a live catalog |
| GH Archive | Hourly public GitHub events since 2011, also on BigQuery | Event stream, not current repo records | Site content CC BY 4.0. Event data includes third-party material | HTTP download of hourly files. BigQuery free tier then query cost |
| OpenDigger hourly archive | GH Archive compatible event files from 2026-09-06 | Same Events API limits as any crawler of that API | CC0 | Public download of hourly files |
| OpenSSF Scorecard API | Check scores, including Maintained | Weekly scan of more than 1.3 million repos | Results CDLA-Permissive-2.0 | CDN-cached REST. No separate public quota found |
| Libraries.io API | Repo metadata, rank, contributions, maintenance files | Open source repos on GitHub, GitLab, Bitbucket | API key required. Open data dumps CC BY-SA 4.0 | 60 requests/minute |
| Libraries.io open data | Historical dump | Last dump January 2020. No newer dump planned | CC BY-SA 4.0 | Download only. Too old as a current catalog |
| Software Heritage | FOSS archive of origins, visits, commits, releases. Metadata, not stars | January 2026 figures: 440 million+ projects. GitHub is the dominant forge | API metadata treated as factual. No massive extraction through the public API. Personal data restrictions. Graph dataset CC BY 4.0 | Anonymous API about 120 requests/hour on most routes, 10/hour on origin search. Bulk access needs a separate agreement or mirror |
| World of Code | Cross-referenced public git commits, authors, projects, forks | About 351 million raw repositories, corpus V2605 | Metadata CC BY 4.0. Ethical charter applies. Registration required | API key. No public numeric quota found |
| ClearlyDefined | Licence and source-location metadata, including GitHub URL | Harvested packages and git coordinates | Public data API | Other GET endpoints 2,000 requests/minute |
| GHTorrent | Historical GitHub mirror | Discontinued. Last public dump 2021. Site gone | Not usable as a current source | None |
| OpenSSF Criticality Score | Derived criticality values | Public GCS/BigQuery data removed 2026-08-29. Last successful run July 2025 | Not usable as a current source | None |

Google sources found in this pass are Open Source Insights / deps.dev, the frozen BigQuery `github_repos` snapshot, and GH Archive, which Google hosts. The FOSS archive found is Software Heritage. World of Code is a related research corpus, not a public product API for a catalog.

Packagist already exposes GitHub stars, watchers, forks and open issues. That is Packagist data, not a GitHub crawl.

### Update 2026-12-29

- **ecosyste.ms is no longer a source provider for us — treat it as a competitor.** All three ecosyste.ms endpoints returned HTTP 402 Payment Required on live polite calls; the 15,000/hour polite pool from 2026-12-27 is gone. The operator now sells what it used to serve openly, and the published dataset and dumps are frozen. Kept in the source table above so the history is visible, but it is no longer part of Datio's fetch plan. Reconsider only if an affordable paid tier or a renewed open pool appears.
- **deps.dev is a first-class additional source**, planned alongside the GitHub fetch. Confirmed live on 2026-12-29 against `laravel/framework`: full project response with `starsCount`, `forksCount`, `openIssuesCount`, `license` (SPDX), `description`, `homepage`, and the complete OpenSSF Scorecard embedded (14 checks, overall score, per-check reason and details). It covers only about a third of our GitHub fields and does not carry `pushed_at` or `topics`, so it does not replace the GitHub fetch. It adds the whole Scorecard, which we would otherwise have to pull from the Scorecard API separately, and the `Maintained` check becomes our primary maintenance signal until a richer issue-quality source exists. Fetch costs no GitHub rate budget. A dedicated source crate `datio-source-deps-dev` fetches the project record for every GitHub (and later GitLab / Bitbucket) order where deps.dev has data, stores stars/forks/open issues per source separately from GitHub, stores the Scorecard, and exposes it through the shared order model. Treating it as its own source, not as a GitHub sub-call, keeps rate-limits, modes and signal provenance clean.

### Signal notes

- **`open_issues` alone is not a quality signal.** A high count usually reflects project size and age, not neglect; a low count can mean an empty repo. Useful signals derived from issues require richer data: response time to the first issue reply, share of issues without any maintainer response, median close time, stale-issue ratio, bot vs. human activity. `open_issues_count` from GitHub and `openIssuesCount` from deps.dev stay as raw counters. For Laraverse v1, the Scorecard `Maintained` check from deps.dev serves as the maintenance proxy (commits and issue activity in the last 90 days, normalized 0–10). A follow-up issue defines the derived quality signal and the fetch path (GitHub GraphQL Issues crawl for tier-1 repos, or a paid issue source if one becomes available again). A REST-based full Issues crawl is not viable within the GitHub rate budget.

## Agreed approach

Recorded on 2026-12-27.

There is one shared order table for repositories. Packagist, crates.io, npm and Go report repository URLs into that table. Search discovery and projects outside the registries use the same table. A row is identified by host and path, so `github.com/laravel/framework` and `gitlab.com/gitlab-org/gitlab` are two orders in the same list. After a successful fetch the row stores a timestamp and the relation to the stored repository.

GitHub is the first host to fetch, because most package repositories needed here are on GitHub. GitLab, Bitbucket and later hosts use the same table. Hosts whose fetch does not exist yet may already stand in the table and stay unfetched. The four registry sources do not keep their own order tables.

The first implementation stores fetched values. It does not compute maintenance, development or popularity scores.

The first fetch uses GitHub. The source is named GitHub because that is the upstream. Another catalog would need another source name.

The first slice reports repository URLs already stored by the four sources. Laravel membership and Search discovery stay later stages.

The first slice stores repository-level GitHub fields. It does not store contributor identities.

This pull request delivers that first operable slice: the shared order table, harvest from the four registry sources, and GitHub fetch. Remaining coverage goals and open questions stay on this issue. The issue stays `active` so a merge of the first slice does not close unfinished coverage work.

`Cargo.lock` is inseparable from adding the two crates, so `repo/rust` is listed in `affects`.

## Crates

Recorded on 2026-12-27.

There are two crates.

`datio-source-repositories` owns the shared order table. It depends on [`datio-core`](../../../crates/datio-core/README.md) and [`datio-sync`](../../../crates/datio-sync/README.md).

`datio-source-github` owns the GitHub schema and fetch jobs. It depends on `datio-source-repositories`, [`datio-core`](../../../crates/datio-core/README.md) and [`datio-sync`](../../../crates/datio-sync/README.md). [`moox-jobs`](../../../crates/moox-jobs/README.md) executes the jobs.

[`datio-source-packagist`](../../../crates/datio-source-packagist/README.md), [`datio-source-crates-io`](../../../crates/datio-source-crates-io/README.md), [`datio-source-npm`](../../../crates/datio-source-npm/README.md) and [`datio-source-go`](../../../crates/datio-source-go/README.md) depend on `datio-source-repositories` and report repository URLs through it. A worker app only registers the crates it runs. There will be many workers, so the URL handoff cannot live in one worker blueprint.

`datio-source-repositories` does not depend on the four registry crates or on `datio-source-github`. Datio Core keeps identity, the source catalog and status. It does not own repository schemas.

A worker that runs these sources still lists the crates and registers their providers. Today that composition root is [`datio-worker`](../../../blueprints/datio-worker/README.md).

## Open questions

- How Laravel membership is decided for Packagist, crates.io, Go and npm before the dependency graph is complete. Packagist, crates.io and Go are tracked in [qhbs1](source-packagist_persist-laravel-membership_qhbs1.md) with a persistent per-source classification (direct, indirect, name-adjacent, third-party clone). npm needs the same persistent determination, but from the opposite direction (Laravel packages that consume npm packages), and gets its own follow-up issue.
- How Search API discovery finds Laravel-related packages, apps and projects that have no dependency edge and may be missing from the four sources.
- Whether GitHub Acceptable Use allows Datio and Laraverse to store and republish the collected metadata.
- Whether a later GitLab or Bitbucket fetch becomes its own source crate that also depends on `datio-source-repositories`.

## Done when

- The source inventory in this issue stays current enough to choose a fetch path.
- The scopes `datio/datio-source-repositories` and `datio/datio-source-github` stay registered.
- The remaining open questions are decided and recorded here or in child issues.
- Repository metadata needed for later sorting is stored as fetched values, without computed maintenance, development or popularity scores.
- Coverage goals 1 to 4 have an agreed identification method, including the chicken-and-egg cases and discovery outside the registries.
