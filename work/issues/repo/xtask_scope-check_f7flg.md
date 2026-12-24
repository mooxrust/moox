---
id: f7flg
title: Detect changes outside the declared scope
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

# Detect changes outside the declared scope

## Description

`just scope` is to compare a branch with `main` and fail on files outside `scope` and `affects`. Today the scope is only a rule.

## Done when

- A file outside the declared scopes fails the check with its path and scope.
- Shared files are always allowed.
