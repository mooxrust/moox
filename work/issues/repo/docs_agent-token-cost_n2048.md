---
id: n2048
title: Reduce AI agent token consumption and operating costs
type: task
status: open
priority: 4
scope: [repo/docs]
affects: [repo/xtask]
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Reduce AI agent token consumption and operating costs

## Description

Measure how much context AI workers load for typical repository tasks. Build on the [scope-based reading rules](../../README.md#what-to-read). Review duplicate instructions, repeated file reads, broad repository queries and verbose tool output. Keep required checks and relevant diagnostics available.

## Cursor

- Evaluate `.cursorignore` for generated files and irrelevant build output.
- Test file-specific rules in `.cursor/rules` with separate patterns:
  - `globs: ["**/*.php", "**/*.rs"]`
  - `globs: ["**/*.tsx", "**/*.ts"]`
- Use `@File` mentions to select the relevant files explicitly.

## Context compression

Ask Jessica or Gregor which MCP servers and tools they recommend for context compression. Compare them with targeted file selection on the same tasks and check whether compression loses relevant instructions or error details.

## Done when

- Record token usage and available cost data per worker before and after the changes on comparable tasks, including any tool overhead.
- Document which changes save tokens and how to reproduce the measurements. Identify any missing usage data.
- Verify that the same acceptance criteria and repository checks still pass and document any quality trade-offs.
