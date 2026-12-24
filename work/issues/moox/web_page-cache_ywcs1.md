---
id: ywcs1
title: Cache and prewarm website pages
type: feature
status: open
priority: 5
scope: [moox/moox-web]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Cache and prewarm website pages

## Description

The static file cache for MiniJinja pages, on-demand rendering and automatic prewarming from the [conventions](../../../README.md#conventions) are missing.

## Done when

- Pages are rendered once and then served from the cache.
- A content change renews the affected pages.
