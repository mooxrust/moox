---
id: w3bhy
title: Serve the Scalar docs script from the app
type: bug
status: active
priority: 1
scope:
- moox/moox-api
affects:
- moox/moox-test
parent: nvp9s
blocked_by: []
assignee: alf_grok_moox-api_selfhost-scalar-docs
github: null
---

# Serve the Scalar docs script from the app

## Description

GET /api/admin/v1/docs serves the default HTML of utoipa-scalar 0.3.0. That page loads Scalar from https://cdn.jsdelivr.net/npm/@scalar/api-reference with no version, no file path and no integrity attribute. The docs route requires an Admin or Super-Admin session. A script replaced at that CDN URL would run in the admin origin with that session.

The maintainer decided on 2026-12-29 to pin the Scalar standalone file and serve it from the app. The docs page must not load third-party scripts.

## Done when

- The docs HTML loads Scalar only from the same origin.
- The served Scalar file is a pinned standalone build, and the docs page does not reference jsDelivr or another CDN.
- Guests cannot load the docs page or the Scalar script.
- Admin and Super-Admin can still open the docs.
- The Moox API README describes the self-hosted Scalar script.
