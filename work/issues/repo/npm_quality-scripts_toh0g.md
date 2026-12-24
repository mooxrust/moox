---
id: toh0g
title: Add lint, test and format scripts to all packages
type: task
status: open
priority: 3
scope: [repo/npm]
affects: [moox/moox-jobs, moox/moox-test, moox/moox-webshell, datio/datio-worker, datio/datio-webshell]
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Add lint, test and format scripts to all packages

## Description

The five frontend packages declare `build` and `typecheck`, but no `lint`, `test` or `format`. `just lint`, `just test` and `just format` skip them without a notice.

## Done when

- Every package has the three scripts and passes them.
