---
id: a1y7q
title: Switch the packages from Vite to Vite+
type: task
status: done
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

The [tech stack](../../../README.md#tech-stack) names Vite+ as the toolchain. All five [packages](../../../packages/README.md) now use the local `vp` CLI. The two source libraries retain declaration-only output.

## Done when

- All packages build through `vp`, or the README names Vite as the toolchain.
