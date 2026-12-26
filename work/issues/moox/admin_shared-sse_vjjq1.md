---
id: vjjq1
title: Provide a shared SSE layer for admin packages
type: feature
status: open
priority: 4
scope: [moox/moox-admin]
affects: [moox/moox-jobs, moox/moox-api]
parent:
blocked_by: [ucdz9]
assignee:
github:
---

# Provide a shared SSE layer for admin packages

## Description

Jobs uses SSE at `/api/jobs/stream` with its own connection, watchdog and polling fallback. The rest of the admin stack has no shared layer, so the next package would build the same again.

The layer covers server and browser. Streams run through [Moox API](api_v1_ucdz9.md) with the same session, permission and tenant checks as other requests.

## Open

Review finding, recorded so it is not only in chat:

- The scope of this issue is `moox/moox-admin`. The streams themselves run through Moox API.

## Done when

- Packages receive live updates through one shared layer, including the polling fallback.
- Jobs uses it, and its own connection, watchdog and fallback are removed.
- A resource in `moox-test` updates live. A stream ends when the session ends or the right is withdrawn.
