---
id: x4uqj
title: Keep the Jobs UI usable when a snapshot request fails
type: bug
status: active
priority: 1
scope: [moox/moox-jobs]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee: claude/project-thread-jbi3o8
github:
---

# Keep the Jobs UI usable when a snapshot request fails

## Description

While polling, one failed snapshot request replaces the whole UI with an error message, although earlier data is still available. An open dialog is lost.

`app.tsx` returns early on `query.isError` and does not check whether `query.data` exists.

## Done when

- A failed refresh keeps the last data visible and shows a notice.
- An open dialog survives a failed refresh.
- Without any earlier data, the error with a retry is still shown.
