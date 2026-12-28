---
id: oj155
title: Store all data received from crates.io and Go
type: bug
status: active
priority: 4
scope:
- datio/datio-source-crates-io
- datio/datio-source-go
affects: []
parent: null
blocked_by: []
assignee: alf_claude_datio-sources_store-all-received-data
github: null
---

# Store all data received from crates.io and Go

## Description

The maintainer decided on 2026-12-28 that every Datio source always stores all data it receives, and asked directly for this change. crates.io API responses and the Go go.mod and .info documents are already kept whole. Four gaps remain. Sparse index files are reduced to dependencies and yanks, which loses pubtime, features2, v and any later field. The Go vulnerability module index is downloaded daily and discarded. Unknown fields of Go module index entries are dropped. A NUL byte makes a go.mod file disappear and prevents a crates.io API response from being stored. Whole index files per crate were chosen over rows per version: a sample of 8,000 of 429,129 files projects to about 1.5 GB for all crates, against about 5.2 GB for a full row per version. No further upstream requests are made.

## Done when

- Every fetched sparse index file is stored whole, and a test proves that an unknown field survives.
- The Go vulnerability module index is stored whole, one row per module.
- Unknown fields of Go module index entries are stored.
- Only the NUL bytes are removed from go.mod files, Go documents, index files and crates.io API responses.
- The number of upstream requests does not change.
