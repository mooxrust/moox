---
id: oa7w9
title: Replace the skeleton frontends of the generated apps
type: feature
status: open
priority: 3
scope: [repo/xtask]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Replace the skeleton frontends of the generated apps

## Description

Generated apps other than `moox-test` keep the skeleton frontend with Vite+, npm and `package-lock.json`, while crate UIs live in `packages/` with pnpm. `just check`, `just test` and `just lint` do not cover those skeleton frontends.

## Done when

- Generated apps have no second frontend toolchain beside `packages/`, or the quality gates cover it.
