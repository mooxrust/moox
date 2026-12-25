---
id: b3byi
title: Show issues across branches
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

# Show issues across branches

## Description

`STATUS.md` shows only the checked-out state. `just issues [scope]` includes all branches with branch and age, `just context <scope>` the issues to read for a scope. The separate write commands are tracked in [viept](xtask_issue-commands_viept.md).

## Done when

- `just issues` lists issues that exist only on another branch.
- `just context` follows the reading rules in `work/README.md`.
- Show the branch, age and competing claims for each issue ID. Keep local-only work visible offline and disclose stale remote data. Distinguish stale branches after squash merges from new work.
