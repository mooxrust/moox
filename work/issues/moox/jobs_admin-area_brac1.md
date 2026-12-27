---
id: brac1
title: Register Moox Jobs as an area of the shared admin
type: feature
status: open
priority: 4
scope: [moox/moox-jobs]
affects: [moox/moox-admin]
parent: karc4
blocked_by: [karc4]
assignee:
github:
---

# Register Moox Jobs as an area of the shared admin

## Description

Jobs runs as a standalone UI at `/jobs`. Registration in a shared Admin Panel and the shared shell are open.

The [admin shell and layouts](admin_shared-ui_karc4.md) must be done before the Jobs integration. The [Jobs conversion](jobs_convert-the-jobs-ui-to-the-shared-admin-components-and-layouts_dc7k0.md) moves the pages onto the central components and layouts.

## Done when

- Jobs appears in the shared admin of a platform at `/admin/jobs`.
- Jobs still runs on its own, without requiring the composed platform or a separate shell application.
