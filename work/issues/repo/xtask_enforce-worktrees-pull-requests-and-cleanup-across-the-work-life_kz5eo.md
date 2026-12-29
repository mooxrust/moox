---
id: kz5eo
title: Enforce worktrees, pull requests and cleanup across the work lifecycle
type: task
status: active
priority: 4
scope:
- repo/xtask
affects:
- repo/docs
parent: null
blocked_by: []
assignee: alf_claude_repo_enforce-work-lifecycle
github: null
---

# Enforce worktrees, pull requests and cleanup across the work lifecycle

## Description

The working agreements require a dedicated worktree and cleanup after merge, but nothing enforces them. Workers claimed issues in the primary checkout, left merged worktrees behind, asked before opening pull requests, and forgot to pull and restart running queue workers after a merge. Most pull requests link their issue on a working branch, so the link returns 404 once the branch is deleted. just deps hides available updates in a green log and only looks for newer releases of laravel-rust, the Laravel CLI and just. The maintainer requested these changes directly on 2026-12-29.

## Done when

- Starting work begins with checking and removing the worker's own finished worktrees. A command removes only clean worktrees whose pull request is merged and reports why it keeps the others.
- issue-create and issue-claim refuse the primary checkout, with an explicit option for disposable remote checkouts.
- The rules state that a worker opens the pull request without asking once the assigned work is finished and checked. Merging still needs a human.
- A pull request check requires a permanent link to the issue at a commit.
- The rules describe how to pull, build, migrate and restart the affected platforms after a merge.
- just deps also reports newer releases of Rust, pnpm and direct dependencies, and CI shows its warnings on the pull request. Workers run it when they start.
