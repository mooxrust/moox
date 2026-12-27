---
id: xxau2
title: Move the Datio dashboard into the shared admin shell
type: feature
status: open
priority: 4
scope: [datio/datio-webshell]
affects: [moox/moox-admin, datio/datio-core, datio/datio-worker]
parent: karc4
blocked_by: [karc4]
assignee:
github:
---

# Move the Datio dashboard into the shared admin shell

## Description

The dashboard is an island: `datio-webshell` is a second shell beside `moox-webshell`. That was acceptable for the first slice. The [admin shell and layouts](../moox/admin_shared-ui_karc4.md) replace both shells and must be done first. The [Datio conversion](worker_convert-the-datio-dashboard-to-the-shared-admin-components-and-l_bbdyk.md) moves the pages onto the central components and layouts.

## Done when

- The Datio dashboard runs in the same shell as the other Moox packages under the common `/admin` namespace.
- The Datio shell's `/jobs` link is migrated to `/admin/jobs`, with navigation and links updated.
- `packages/datio-webshell` is removed.
