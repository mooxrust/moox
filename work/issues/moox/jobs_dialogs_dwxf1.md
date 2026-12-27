---
id: dwxf1
title: Complete dialogs, messages and toasts in the Jobs UI
type: feature
status: open
priority: 4
scope: [moox/moox-jobs]
affects: [moox/moox-components, moox/moox-admin]
parent:
blocked_by: [dc7k0]
assignee:
github:
---

# Complete dialogs, messages and toasts in the Jobs UI

## Description

Confirm dialogs and action toasts exist as a first slice. The remaining topics are modals, messages and toasts for all operator actions.

The [shared UI foundation](components_ui-foundation_y9huf.md) defines dialogs and toasts. The `moox-admin` package implements them. Jobs uses them after the [Jobs conversion](jobs_convert-the-jobs-ui-to-the-shared-admin-components-and-layouts_dc7k0.md) instead of building its own set.

## Done when

- Every action reports success, partial success and failure in the same way.
- Final actions ask for confirmation.
