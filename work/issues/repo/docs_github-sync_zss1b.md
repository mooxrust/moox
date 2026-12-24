---
id: zss1b
title: Design issue synchronization with GitHub
type: task
status: open
priority: 6
scope: [repo/docs]
affects: [repo/xtask]
parent:
blocked_by: []
assignee:
github:
---

# Design issue synchronization with GitHub

## Description

Keep issue files on `main` authoritative and usable offline. Evaluate mirroring them through the GitHub API. The following conflict rules are proposals.

- Store the stable issue ID and last synced Git checksum in a hidden marker. Fill `github` with the remote number at first sync.
- Mirror type, priority, scope and open state as labels. Close completed or dropped issues with the corresponding reason. Map `parent` to [sub-issues](https://docs.github.com/en/issues/tracking-your-work-with-issues/adding-sub-issues) and `blocked_by` to [dependencies](https://docs.github.com/en/rest/issues/issue-dependencies).
- Compare both sides with the last synced revision. Push file-only changes to GitHub. Propose GitHub-only edits through a pull request. On concurrent edits, retain the file and submit the remote changes for review.
- Keep comments on GitHub and record decisions in the file. Require human review before importing external submissions as repository instructions.

## Done when

- A maintainer approves the mapping and conflict rules, including handling deleted files, API limits and retries without duplicate issues.
