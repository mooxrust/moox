---
id: zd6op
title: Close issues before review and prune finished ones
type: task
status: active
priority: 5
scope:
- repo/xtask
affects:
- repo/docs
parent: null
blocked_by: []
assignee: alf_claude_repo_prune-issues
github: null
---

# Close issues before review and prune finished ones

## Description

Pull requests need one clear closing sequence, and finished issues accumulate in work/. The implementer closes the issue before opening the pull request, the reviewer leaves the branch unchanged, and a human approves the merge. A separate command removes finished issues later, once main has recorded them and nothing refers to them.

## Done when

- The work contract describes the sequence from the closing commit to the merge.
- just issue-prune removes only issues recorded as done on origin/main that no other file mentions.
- just issue-prune --dry-run lists the same result without changing files.
