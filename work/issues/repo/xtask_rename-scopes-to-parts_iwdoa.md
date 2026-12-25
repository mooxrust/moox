---
id: iwdoa
title: Rename scopes to parts and list them by app
type: task
status: open
priority: 2
scope: [repo/xtask]
affects: [repo/docs]
parent:
blocked_by: [hg426]
assignee:
github:
---

# Rename scopes to parts and list them by app

## Description

A package named Moox Scope is coming. The work term "scope" would be confused with it. The [current list](../../scopes.md) also does not show which app runs which crates.

This waits for hg426. Its branch edits the same list and adds the crates `moox-core` and `moox-tenancy`.

## Decided by the maintainer

- The new term is **part**: an app, a crate, a package or a repository area such as `repo/docs`.
- The list is rebuilt around the apps. Each app is a block with a heading, a short description and a table of its crates.

"Component" was rejected because it is used for frontend components. "Module" and "area" were rejected as well.

## Proposed renaming

| Today | New |
| --- | --- |
| `work/scopes.md` | `work/parts.md` |
| `scope:` in issues | `parts:` |
| `affects:` in issues | unchanged |
| `just scope` | `just parts` |
| `--scope` of `just issue-create` | `--part` |
| `MOOX_SCOPE_BASE`, `MOOX_SCOPE_BRANCH` | `MOOX_PARTS_BASE`, `MOOX_PARTS_BRANCH` |

The names themselves, such as `moox/moox-jobs`, and the wildcards stay the same.

## Apps and crates today

Local path dependencies in the blueprints at `bdf92bc`:

| App | Direct crates |
| --- | --- |
| `moox`, `laraverse`, `alf-mx` | `moox-jobs`, `moox-schedule` |
| `moox-test` | `moox-jobs`, `moox-schedule`, `moox-test` |
| `datio-central`, `datio-api`, `datio-web` | `moox-jobs`, `moox-schedule`, `datio-core` |
| `datio-worker` | `moox-jobs`, `moox-schedule`, `datio-core`, `datio-source-crates-io`, `datio-source-go`, `datio-source-npm`, `datio-source-packagist` |

All Datio apps also receive `datio-sync` through `datio-core`.

## Open proposals

- Mark crates that an app receives only through another crate.
- List planned crates with the state `planned` under the app they are meant for.
- Let `just work-check` compare the tables with the blueprint `Cargo.toml` files, so they cannot become outdated.
- Decide where frontend packages without a crate, such as `moox-webshell`, and planned apps are listed.

## Migration

- A crate can appear under several apps. The parser reads names from the first table column, so app headings need their own rule.
- `just issues` and `just context` read issues from other branches. They must still understand `scope:` there, or older branches lose their assignment in the overview.
- Open branches must adopt the new field and file name. Announce the change to active workers.

## Done when

- Every app block shows its description and crates, and every name from the old list is still registered.
- Issues, template, commands, CI, the pull request template and the rules use "part". No use of "scope" in the old meaning remains, apart from compatibility code.
- Tests cover the new list format and issues that still use `scope:` on other branches.
- `just status`, `just work-check`, the `xtask` tests and the renamed path check pass.
