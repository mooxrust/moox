---
id: c7cpo
title: Keep the longest GitHub fetch pause
type: bug
status: done
priority: 4
scope: [datio/datio-source-github]
affects: []
parent: tw2gi
blocked_by: []
assignee: alf_claude_datio-source-github_fetch-reliability
github:
---

# Keep the longest GitHub fetch pause

## Description

`pause_for` in `crates/datio-source-github/src/jobs.rs` sets `github.sync_state.paused_until` to `now() + seconds` unconditionally. When several `FetchRepository` jobs are in flight, a later response with a short wait can replace a longer pause. For example, a `Retry-After: 1` from one job can end the one-hour pause that another job set after HTTP 401, or a pause that runs until `X-RateLimit-Reset`. Dispatch then resumes early and sends requests GitHub has asked to hold.

The impact is small: with the default worker concurrency of 4, a few extra requests reach GitHub before the next limit response pauses dispatch again. Found in the independent review of [PR #37](https://github.com/mooxrust/moox/pull/37#issuecomment-8149270991).

Proposal: keep the later end time, for example `SET paused_until = GREATEST(coalesce(paused_until, now()), now() + ({seconds} * interval '1 second'))`.

## Done when

- A shorter pause never replaces a longer pause that is still running in `github.sync_state.paused_until`.
- A test in `crates/datio-source-github/src/jobs.rs` sets a long pause, then a shorter `Retry-After` wait, and asserts that `paused_until` still holds the longer end time. It calls the pause functions directly, because a job that starts during a pause sends no request.
