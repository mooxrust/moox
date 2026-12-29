---
id: s3f7r
title: Fetch package.json from GitHub for Packagist, crates.io and Go packages
type: feature
status: open
priority: 4
scope:
- datio/datio-source-github
affects:
- datio/datio-source-packagist
- datio/datio-source-crates-io
- datio/datio-source-go
- datio/datio-source-repositories
- datio/datio-worker
- laraverse/laraverse
parent: tw2gi
blocked_by: []
assignee:
github: null
---

# Fetch package.json from GitHub for Packagist, crates.io and Go packages

## Description

Packagist, crates.io and Go each publish the manifest of their own ecosystem (composer.json, Cargo.toml, go.mod). None of them publishes the `package.json` of the package. A modern Laravel package commonly ships both a composer.json (PHP deps) and a package.json (Inertia, Vite, Tailwind, Echo, Precognition). The same shape exists for laravel-rust crates and goravel modules that bundle a Vite frontend.

The npm deps of a Packagist / crates.io / Go package are today unknown to Datio. They distinguish a Blade-only legacy package from an Inertia or Livewire package, and more generally separate a package with a modern frontend story from one without. The signal is useful for Laraverse ranking and for later classification refinements.

The only source of this `package.json` is the GitHub repository of the package. The call is less frequent than the main `GET /repos/{o}/{r}` fetch: the manifest changes rarely, and only a subset of packages ship one at all.

## Scope

Add a job to `datio-source-github` that fetches `package.json` from the default branch of every repository linked to a Packagist, crates.io or Go order. Store the raw content, the fetch timestamp, and any parse error. Make the result available to later classification and ranking code, keyed by the repository ID we already use.

Out of scope: npm packages (they already have their `package.json` via the packument), standalone GitHub repos that are not linked to any registry order (covered by qhbs1 metadata classification), and other manifest files beyond `package.json`.

## Fetch path

Two realistic options. Decide during implementation after a small benchmark.

1. **GitHub Contents API** — `GET /repos/{o}/{r}/contents/package.json`. One call per repo. Costs one point against the 5,000/hour budget. Simple, works today.
2. **GitHub GraphQL** — `object(expression:"HEAD:package.json") { ... on Blob { text } }`. One query can fetch several manifests at once (`package.json`, `composer.json`, `Cargo.toml`, `go.mod`, `README.md`) for the same repo in one call. Cheaper per repo, especially once [qhbs1](source-packagist_persist-laravel-membership_qhbs1.md) also wants the README. GraphQL budget is 5,000 points/hour and most fields cost 1 point.

Expected scale: ~9,500 repos known today, ~500,000 eventually. Refresh cadence stays coarse: initial fetch once per repo, then re-check on `pushed_at` change (so no refresh unless the repo actually moved).

## Storage

A new table under `github`, for example `github.repository_files` with columns `repository_id`, `path`, `content` (text or jsonb for parsed JSON), `fetched_at`, `etag`, `status` (`present`, `missing`, `parse_error`). Keyed by `(repository_id, path)`. Keep the raw content so later extractors (dep parsing, version extraction, framework hints) can run against stored data instead of re-fetching.

Do not normalize npm deps into their own table here. That is a later derivation step, and it mirrors the trade-off already made for npm itself (jsonb in `npm_registry.versions.metadata`). Normalization lives in a follow-up if query cost justifies it.

## Interaction with the main GitHub fetch

The main `/repos/{o}/{r}` fetch stays on its own cadence (initial + refresh). The `package.json` fetch is a separate job, dispatched less often, with its own queue priority so it never crowds out the main fetch. Trigger on:

- A new order becoming `fetched` (first `package.json` fetch after the repo is known).
- The main fetch observing a different `pushed_at` since the last stored `package.json` fetch.
- Manual reclassification runs.

Rate-limit accounting shares the GitHub token budget. The dispatcher must respect the main fetch's priority.

## Interaction with qhbs1

[qhbs1](source-packagist_persist-laravel-membership_qhbs1.md) needs the README from GitHub for metadata-adjacent classification. If GraphQL is chosen, one query can retrieve `package.json`, `composer.json` (for standalone repos), `README.md` and more in one call. The two issues share the same fetch infrastructure. Coordinate the storage shape so both consume `github.repository_files`.

## Done when

- Every repository linked to a Packagist, crates.io or Go order has either a stored `package.json` (with raw content and parsed JSON), or a stored absence marker (`missing` / `parse_error`).
- The fetch runs on a separate, lower-priority schedule and never starves the main GitHub fetch.
- Refetch triggers on a `pushed_at` change, not on a fixed interval.
- Tests cover present, missing, invalid JSON, HTTP 404 and rate-limit cases.
- Laraverse can distinguish "Laravel package with a modern frontend story" from "Blade-only package" using the stored data.
- The README-fetch path from qhbs1 is aligned with this job, so no duplicate GitHub call per repo.
