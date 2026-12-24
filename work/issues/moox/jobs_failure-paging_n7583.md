---
id: n7583
title: Page through failures without delay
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

# Page through failures without delay

## Description

Paging through failures reacts late, up to 4 seconds in a browser check. `Failures` in `jobs.tsx` reads the page from the URL hash but does not listen for hash changes, so it waits for the next snapshot. `Runs` in the same file already listens.

## Done when

- A click on the pagination loads the requested page immediately.
- Browser back and forward change the page as well.
