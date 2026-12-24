---
id: u89iy
title: Refresh recent runs, slow jobs and individual failures while the page is live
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

# Refresh recent runs, slow jobs and individual failures while the page is live

## Description

"Recent runs" and "Slow jobs" do not update while the page is live. The runs query in `jobs.tsx` has no refetch interval and does not follow the snapshot. The list of individual failures has the same gap.

## Done when

- All three lists show new entries without a reload, over SSE and while polling.
- Paging does not jump when a list refreshes.
