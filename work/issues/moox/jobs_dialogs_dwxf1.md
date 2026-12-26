---
id: dwxf1
title: Complete dialogs, messages and toasts in the Jobs UI
type: feature
status: open
priority: 4
scope: [moox/moox-jobs]
affects: [moox/moox-components]
parent:
blocked_by: [y9huf]
assignee:
github:
---

# Complete dialogs, messages and toasts in the Jobs UI

## Description

Confirm dialogs and action toasts exist as a first slice. The remaining topics are modals, messages and toasts for all operator actions.

The [shared UI foundation](components_ui-foundation_y9huf.md) provides dialogs and toasts. Jobs uses them instead of building its own set.

## Done when

- Every action reports success, partial success and failure in the same way.
- Final actions ask for confirmation.
