---
id: hmcz8
title: Keep daily npm OSV archives
type: bug
status: active
priority: 3
scope:
- datio/datio-source-npm
affects: []
parent: null
blocked_by: []
assignee: alf_herd_datio_npm-osv
github: null
---

# Keep daily npm OSV archives

## Description

FetchAdvisories drops the downloaded bytes and the normal request timeout is too short for the full OSV archive.

## Done when

- Store complete validated daily archives and preserve prior data on errors. Test successful and failed downloads.
