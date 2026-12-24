---
id: dwxf1
title: Complete dialogs, messages and toasts in the Jobs UI
type: feature
status: open
priority: 4
scope: [moox/moox-jobs]
affects: []
parent: karc4
blocked_by: []
assignee:
github:
---

# Complete dialogs, messages and toasts in the Jobs UI

## Description

Confirm dialogs and action toasts exist as a first slice. The remaining topics are modals, messages and toasts for all operator actions.

[The shared UI proposal](admin_shared-ui_karc4.md) includes shared confirmations and toasts. Decide on it first, so Jobs does not build its own set.

## Done when

- Every action reports success, partial success and failure in the same way.
- Final actions ask for confirmation.
