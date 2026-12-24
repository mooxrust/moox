---
id: d3d4f
title: Define test coverage targets and quality gates
type: task
status: open
priority: 2
scope: [repo/*]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Define test coverage targets and quality gates

## Description

Legacy priority 2. Proposed classification under the new scheme is P7 (pending triage) until a delivery blocker is confirmed or another priority is agreed.

[CI](all_ci_y2q33.md) will run the checks and [package scripts](npm_quality-scripts_toh0g.md) will bring frontend packages into those checks. Neither issue defines what coverage to measure or which results should block a merge. Start with moox-schedule and datio-source-go, where test counts alone tell us little about the behavior covered.

## Done when

- Record a reproducible baseline for Rust and frontend packages, distinguishing unmeasured code from zero coverage and explaining exclusions.
- Identify critical untested behavior and link follow-up issues for the gaps.
- Document the agreed targets, which checks block a merge, how regressions are detected and how exceptions are reviewed. Show how a passing, failing or unavailable result appears on a PR.
