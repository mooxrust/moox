---
id: l0hgk
title: Optimize pull request checks by changed paths
type: task
status: open
priority: 4
scope:
- repo/*
affects: []
parent: null
blocked_by: []
assignee: null
github: null
---

# Optimize pull request checks by changed paths

## Description

Avoid unnecessary CI work while retaining repository checks.

## Done when

- Markdown and TypeScript changes use lightweight checks.
- Cache dependencies and generate only affected apps with a safe full fallback.
