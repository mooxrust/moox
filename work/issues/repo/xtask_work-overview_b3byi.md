---
id: b3byi
title: Show issues and plans across branches
type: feature
status: open
priority: 4
scope: [repo/xtask]
affects: [repo/docs]
milestone:
plan: repo/docs_work-structure
parent:
blocked_by: []
assignee:
github:
---

# Show issues and plans across branches

## Description

`STATUS.md` shows only the checked-out state. `just issues [scope]` is to include all branches with branch and age, `just context <scope>` the plans to read for a scope. Commands to create and claim issues belong here as well.

## Done when

- `just issues` lists issues that exist only on another branch.
- `just context` follows the reading rules in `work/README.md`.
- Creating and claiming an issue takes one command each.
