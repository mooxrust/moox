---
id: dqzug
title: Keep every GitHub answer and every reporting source
type: bug
status: active
priority: 4
scope:
- datio/datio-source-github
- datio/datio-source-repositories
affects: []
parent: tw2gi
blocked_by: []
assignee: alf_claude_datio-source-github_keep-all-answers
github: null
---

# Keep every GitHub answer and every reporting source

## Description

Follow-up to eb67l, which was merged before this part was ready. Datio sources always store all data they receive. A refresh replaces the earlier state of a repository, an error keeps only skipped or failed without the reason GitHub gives, and an order names only the first source that reported it. The maintainer asked directly for this change. Measured on 37 repositories, one answer takes about 3 kB, so the full pace of 30 requests per minute adds about 4 GB per month.

## Done when

- Every GitHub answer is kept with its status, including errors and earlier states.
- Every source that reported an order is recorded.
- Tests cover refreshes, errors and several reporting sources.
