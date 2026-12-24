---
id: gcn2v
title: Migrate issue priorities to P1–P7
type: task
status: active
priority: 4
scope: [repo/xtask]
affects: [repo/docs, moox/*, datio/*]
milestone:
plan:
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Migrate issue priorities to P1–P7

## Description

Proposed priority: P4 (important tooling change). The legacy field stores 4 until migration.

The [priority definitions](../../README.md#priorities) already distinguish seven levels. The validator, issue template and status generator still use 1–4 and backlog. Migrate them together so contributors can record the agreed priorities and distinguish deferred work from issues awaiting triage.

## Done when

- The validator and issue template use numeric priorities 1 through 7. Tests cover all seven values and reject missing, out-of-range and legacy backlog values.
- Reassess each open issue against the agreed definitions, including existing assessments in descriptions. Use P6 for deferred or waiting work and P7 for unresolved classifications. Avoid bulk numeric remapping.
- Keep closed records valid without reopening them or changing issue IDs, statuses or ownership.
- The generated index groups issues in P1–P7 order with the agreed labels and identifies P7 as triage. Test the grouping and ordering.
- A local worker regenerates STATUS.md with `just status`, checks the resulting classifications and runs `just work-check` successfully.
