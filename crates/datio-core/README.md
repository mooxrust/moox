# datio-core

Dashboard crate for [`datio-worker`](../../blueprints/datio-worker/README.md). It serves the [`datio-webshell`](../../packages/datio-webshell/package.json) host and the [`datio-worker`](../../packages/datio-worker/package.json) admin package.

Sources keep their schemas and jobs. This crate aggregates their status and exposes the dashboard REST API:

- `GET /api/status` — global queue counts
- `GET /api/sources` — overview plus the problem list
- `GET /api/sources/{source}` — one source
- `GET /api/queues` — the queue view

The four live sources are Packagist, crates.io, Go and npm. GitHub, GitLab, Docker Hub, PyPI, Hex.pm and YouTube appear as planned.

Client routes such as `/queues` return the same shell HTML.

## Current

The start page follows the Sources dashboard: global counters, a problem list, mode filters and compact source rows with expandable details. Modes come from each source's derived [`datio_sync::Mode`](../datio-sync/README.md).

## Strategy

Keep dashboard REST here. Source crates do not register HTTP routes.

## Next

Nothing planned for the cutover dashboard. Laraverse search and further sources stay out of this crate until they exist.
