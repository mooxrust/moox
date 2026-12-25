---
id: a1y7q
title: Switch the packages from Vite to Vite+
type: task
status: active
priority: 5
scope: [repo/npm]
affects: [moox/moox-jobs, moox/moox-test, moox/moox-webshell, datio/datio-worker, datio/datio-webshell]
parent:
blocked_by: []
assignee: alf_codex_repo_add-issues
github:
---

# Switch the packages from Vite to Vite+

## Description

The [tech stack](../../../README.md#tech-stack) names Vite+ as the toolchain. The Moox packages still call Vite directly and do not use the `vp` CLI.

## Done when

- All packages build through `vp`, or the README names Vite as the toolchain.
