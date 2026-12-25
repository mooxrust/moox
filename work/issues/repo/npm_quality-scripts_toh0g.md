---
id: toh0g
title: Add lint, test and format scripts to all packages
type: task
status: done
priority: 2
scope: [repo/npm]
affects: [moox/moox-jobs, moox/moox-test, moox/moox-webshell, datio/datio-worker, datio/datio-webshell]
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Add lint, test and format scripts to all packages

## Description

All five [packages](../../../packages/README.md) now expose lint, test and format scripts through Vite+. Each has an initial unit test.

## Done when

- Every package has the three scripts and passes them.
