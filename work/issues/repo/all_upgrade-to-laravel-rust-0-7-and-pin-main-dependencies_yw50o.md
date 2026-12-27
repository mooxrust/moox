---
id: yw50o
title: Upgrade to Laravel Rust 0.7 and pin main dependencies
type: task
status: active
priority: 2
scope:
- repo/*
affects:
- moox/*
- datio/*
- laraverse/laraverse
- alf/alf-mx
parent: null
blocked_by: []
assignee: alf_grok-2_repo_pin-laravel-rust
github: null
---

# Upgrade to Laravel Rust 0.7 and pin main dependencies

## Description

Laravel Rust 0.7.0 is published and CI on main is red. Pin laravel-rust exactly at 0.7.0 across the workspace, keep generate on that pin, add a just command that reports pin drift and newer main dependency releases, and repair the moox-test waiting-list check that fails after the admin API contract landed on main.

## Done when

- Every crate and blueprint requires laravel-rust =0.7.0, preferably through workspace.dependencies.
- Generate writes the pinned laravel-rust version into generated apps.
- just deps fails when a pinned main dependency does not match the workspace pin and warns when a newer release exists.
- The moox-test waiting-list check compares against the previous waiting list on origin/main without treating the parser source as that list.
- README documents the pin, the Laravel CLI currently used for generate, and just deps.
