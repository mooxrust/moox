---
id: bbdyk
title: Convert the Datio dashboard to the shared admin components and layouts
type: feature
status: open
priority: 4
scope: [datio/datio-worker]
affects: [datio/datio-webshell, datio/datio-core, moox/moox-admin, moox/moox-components, repo/docs]
parent:
blocked_by: [karc4]
assignee:
github:
---

# Convert the Datio dashboard to the shared admin components and layouts

## Description

After the [admin shell and layouts](../moox/admin_shared-ui_karc4.md) exist, the Datio dashboard uses the central admin components and layouts. It does not keep its own buttons, tables or page layouts.

Moving the dashboard into the shared shell stays in [the Datio shell issue](webshell_shared-shell_xxau2.md).

## Done when

- Datio dashboard pages use the shared admin components and layouts.
- Checks report any remaining own implementation of a central component or layout.
