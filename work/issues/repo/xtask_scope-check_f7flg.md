---
id: f7flg
title: Detect changes outside the declared scope
type: feature
status: done
priority: 2
scope: [repo/xtask]
affects: [repo/docs]
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Detect changes outside the declared scope

## Description

The [scope check](../../README.md#checking-changed-paths) validates the branch locally and in pull request CI.

## Done when

- A file outside the declared scopes fails the check with its path and scope.
- Shared files are always allowed. Map each other tracked file to one scope using the fixed registry. Test changes spanning crates, packages and blueprints.
- Report unmapped files and document the limit of path checks. Interface changes can affect consumers even when their files are untouched.
- Add `just scope` to [pull request CI](../../../.github/workflows/ci.yml) with the base revision available and report its result alongside the other checks.
