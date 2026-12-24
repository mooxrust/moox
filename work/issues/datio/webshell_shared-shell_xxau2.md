---
id: xxau2
title: Move the Datio dashboard into the shared admin shell
type: feature
status: open
priority: 3
scope: [datio/datio-webshell]
affects: [moox/moox-admin, datio/datio-core, datio/datio-worker]
milestone:
plan: moox/admin_consistency
parent:
blocked_by: []
assignee:
github:
---

# Move the Datio dashboard into the shared admin shell

## Description

The dashboard is an island: `datio-webshell` is a second shell beside `moox-webshell`. That was acceptable for the first slice. The draft plan replaces both. This issue starts when that plan is accepted.

## Done when

- The Datio dashboard runs in the same shell as the other Moox packages.
- `packages/datio-webshell` is removed.
