---
id: eb67l
title: Keep GitHub fetches moving, current and free of owner profiles
type: bug
status: active
priority: 3
scope:
- datio/datio-source-github
- datio/datio-source-repositories
affects: []
parent: tw2gi
blocked_by: []
assignee: alf_claude_datio-source-github_fetch-reliability
github: null
---

# Keep GitHub fetches moving, current and free of owner profiles

## Description

Found while reviewing the first slice of tw2gi on dff1ba6, before its first live run. A repository that cannot be stored, for example because GitHub returns a NUL byte in its description, keeps its order pending. The dispatcher always takes the lowest pending IDs, so enough of these orders block all others. Every order is fetched exactly once, so stars and archive state become outdated and failed or skipped orders are never tried again. The stored payload contains the owner object with login, account ID and avatar, although only repository metadata is needed. The maintainer asked directly for these fixes.

## Done when

- NUL bytes in a GitHub payload no longer prevent storing the repository.
- An order that keeps failing backs off and does not hold up other orders.
- Fetched, skipped and failed orders become due again after 30 days.
- The stored payload holds an allowlist of repository fields without owner, organization or parent objects.
- Tests cover each case.
