---
id: dc7k0
title: Convert the Jobs UI to the shared admin components and layouts
type: feature
status: open
priority: 4
scope: [moox/moox-jobs]
affects: [moox/moox-admin, moox/moox-components, repo/docs]
parent:
blocked_by: [karc4]
assignee:
github:
---

# Convert the Jobs UI to the shared admin components and layouts

## Description

The current Jobs UI is a starting point for the shared admin look. After the [admin shell and layouts](admin_shared-ui_karc4.md) exist, Jobs uses the central admin components and layouts. It does not keep its own buttons, tables, dialogs or page layouts.

Registration as an admin area stays in [the Jobs admin area](jobs_admin-area_brac1.md). Dialogs and toasts stay in [the Jobs dialogs issue](jobs_dialogs_dwxf1.md).

## Done when

- Jobs pages use the shared admin components and layouts.
- Jobs still runs on its own, with the admin UI delivered by `moox-admin`.
- Checks report any remaining own implementation of a central component or layout.
