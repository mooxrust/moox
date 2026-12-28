---
id: eb67l
title: Keep GitHub fetches moving and current
type: bug
status: done
priority: 3
scope:
- datio/datio-source-github
- datio/datio-source-repositories
affects:
- datio/datio-core
parent: tw2gi
blocked_by: []
assignee: alf_claude_datio-source-github_fetch-reliability
github: null
---

# Keep GitHub fetches moving and current

## Description

Found while reviewing the first slice of tw2gi on dff1ba6, before its first live run. A repository that cannot be stored, for example because GitHub returns a NUL byte in its description, keeps its order pending. The dispatcher always takes the lowest pending IDs, so enough of these orders block all others. Every order is fetched exactly once, so stars and archive state become outdated and failed or skipped orders are never tried again. The maintainer asked directly for these fixes.

The maintainer decided on 2026-12-28 that every Datio source always stores all data it receives, and that the owner of a repository is needed as a developer or an organization, if possible without a further request. An earlier version of this branch limited the stored payload to selected fields. That was dropped.

## Done when

- NUL bytes in a GitHub payload no longer prevent storing the repository.
- An order that keeps failing backs off and does not hold up other orders.
- Fetched, skipped and failed orders become due again after 30 days.
- The whole GitHub response is stored, and the owner login, account ID and type are columns filled from it without a further request.
- The Datio Core README states the storage rule for all sources.
- Tests cover each case.
