---
id: oqnze
title: Use separate Git worktrees for local agents
type: task
status: active
priority: 2
scope: [repo/docs]
affects: [repo/xtask]
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Use separate Git worktrees for local agents

## Description

Concurrent local agents need independent working directories while sharing repository history. Preserve the existing branch and claim protocol.

## Done when

- Document how to discover existing worktrees, create one per local agent branch, initialize dependencies and keep generated apps, ports and databases isolated.
- Demonstrate two simultaneous sessions with independent changes and checks. Document cleanup that preserves uncommitted changes and other workers’ branches and claims.
