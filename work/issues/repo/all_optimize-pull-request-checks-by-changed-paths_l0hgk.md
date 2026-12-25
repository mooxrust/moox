---
id: l0hgk
title: Optimize pull request checks by changed paths
type: task
status: active
priority: 4
scope:
- repo/*
affects: []
parent: null
blocked_by: []
assignee: alf_codex_repo_optimize-ci
github: null
---

# Optimize pull request checks by changed paths

## Description

Avoid unnecessary CI work while retaining repository checks. The [CI contract](../../../README.md#pull-request-ci) describes the result.

In the [baseline run](https://github.com/mooxrust/moox/actions/runs/51695179911) every pull request took 5:33 minutes. Generating the first app took 74 seconds because `laravel new` compiled all dependencies. Each further app took about 5 seconds. `pnpm install` took 1 second, so only Cargo is cached.

Codex claimed the issue and drafted the path selection. The maintainer handed the work to Claude on 2026-12-25. The branch and claim stay unchanged.

## Done when

- Markdown and TypeScript changes use lightweight checks.
- Cache dependencies and generate only affected apps with a safe full fallback.
- A pull request run confirms the full selection, a cold cache and a warm cache.
