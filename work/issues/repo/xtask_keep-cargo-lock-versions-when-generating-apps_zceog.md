---
id: zceog
title: Keep Cargo.lock versions when generating apps
type: bug
status: active
priority: 3
scope:
- repo/xtask
affects: []
parent: null
blocked_by: []
assignee: alf_claude_repo_keep-lockfile-on-generate
github: null
---

# Keep Cargo.lock versions when generating apps

## Description

In a checkout without generated apps, `just generate` starts with `cargo run -p xtask`. Cargo sees a workspace without `apps/` and removes every package from `Cargo.lock` that only the apps need. The refresh after generation adds them again at the newest compatible version. As soon as such a package has a new release, CI fails at `git diff --exit-code Cargo.lock`, as it did on main after PR 46 with `aws-smithy-runtime` 1.17.3. The private `_xtask` recipe already restores the lockfile, but most recipes and `.agents/setup` do not use it.

## Done when

- Every recipe that starts xtask, and .agents/setup, keeps the committed Cargo.lock in a checkout without generated apps.
- Generating all apps in a fresh checkout leaves Cargo.lock unchanged although a newer compatible release exists.
- A failed xtask build leaves Cargo.lock unchanged.
