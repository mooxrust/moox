---
id: ywcs1
title: Cache and prewarm website pages
type: feature
status: open
priority: 5
scope: [moox/moox-web]
affects: [moox/moox-theme, moox/moox-test]
parent:
blocked_by: [mew9a]
assignee:
github:
---

# Cache and prewarm website pages

## Description

The static file cache for MiniJinja pages, on-demand rendering and automatic prewarming from the [conventions](../../../README.md#conventions) are missing.

This work belongs to `moox-web`, after [website routing](web_route-website-requests-through-moox-web_mew9a.md). Cache keys later have to respect site, domain and language, once those contracts exist.

## Open

- What belongs in a cache key: path, site, domain, language, theme, publication state.
- Which responses must never enter the shared cache, including visitor-specific values from the [website definition](api_website_eswoq.md).
- How a content change finds the affected pages.
- Whether prewarming is automatic, manual or both.
- How cache invalidation works with several themes.

## Done when

- Pages are rendered once and then served from the cache.
- A content change renews the affected pages.
- The open cache questions are recorded before implementation starts.
