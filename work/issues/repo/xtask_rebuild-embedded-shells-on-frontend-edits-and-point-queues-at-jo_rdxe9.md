---
id: rdxe9
title: Rebuild embedded shells on frontend edits and point Queues at /jobs
type: bug
status: done
priority: 4
scope:
- repo/xtask
affects:
- repo/docs
- datio/datio-core
- datio/datio-webshell
- datio/datio-worker
parent: null
blocked_by: []
assignee: alf_herd_repo_shell-rebuild-and-queues-link
github: null
---

# Rebuild embedded shells on frontend edits and point Queues at /jobs

## Description

`just dev <app>` ignored `.ts`, `.tsx` and `.css` edits under `packages/`, so changes to an embedded shell (crates using `laravel::embed!("…/dist")`, including `datio-core`, `moox-jobs` and `moox-test`) never reached the running app binary. Herd's `laravel dev` also does not rebuild the embedded bundle, and this constraint was not documented. The reporter hit this while trying to change the Datio navigation; neither the browser nor the docs made the required `just dev <app>` rebuild visible. This issue fixes the watcher, documents the embed and bundles the small Datio UI tweak that pointed the Queues link at a duplicate `/queues` page.

## Done when

- xtask's dev watcher triggers a rebuild for frontend-source edits (.ts, .tsx, .js, .jsx, .css, .svg) under packages/.
- README.md and apps/README.md explain that each crate embeds its frontend bundle and that only just dev <app> or just build <app> refreshes it.
- The Datio shell Queues navigation link targets /jobs and the obsolete /queues page is removed from datio-webshell and datio-worker.
