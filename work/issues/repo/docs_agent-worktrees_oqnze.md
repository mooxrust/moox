---
id: oqnze
title: Use separate Git worktrees for local agents
type: task
status: done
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

The maintainer confirmed existing use and requested a mandatory [worktree workflow](../../README.md#local-agent-worktrees) for all local agents without a new demonstration. Preserve the existing branch and claim protocol.

## Done when

- Document how to discover existing worktrees, create one per local agent branch, initialize dependencies and keep generated apps, ports and databases isolated.
- Document cleanup that preserves uncommitted changes and other workers’ branches and claims.
