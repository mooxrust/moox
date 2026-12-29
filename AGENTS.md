# Moox Rust

This document is for AI agents only. Read [`README.md`](README.md) first for the shared operating contract. Do not copy shared rules into harness-specific instructions. Nested contracts:

- [`apps/README.md`](apps/README.md)
- [`blueprints/README.md`](blueprints/README.md)
- [`crates/README.md`](crates/README.md)
- [`packages/README.md`](packages/README.md)
- [`crates/moox-jobs/README.md`](crates/moox-jobs/README.md)
- [`crates/moox-schedule/README.md`](crates/moox-schedule/README.md)
- [`work/README.md`](work/README.md)
- [`STATUS.md`](STATUS.md)

## Working agreements

The [working agreements](README.md#working-agreements) in the root README are binding for every agent. Read the available current rules at the start of work and before relevant changes, and check your work against them before you commit. If rule versions differ between a local checkout, a branch and GitHub, identify the versions and report the conflict instead of choosing one silently. Do not edit the rules without explicit maintainer authorization.

The essentials:

- Write everything in the repository and on GitHub in English. Chat may be in German.
- [Start](work/README.md#start-work) by checking and removing your own old worktrees. Then fetch, create a new worktree and run `just deps`. Never work in the primary checkout.
- Know your scope, for example `datio/datio-worker`. Use only names from the [fixed list](work/scopes.md). Report changes outside `scope` and `affects` before making them.
- Read only the issues that [matter for your scope](work/README.md#what-to-read), not all of them.
- Never set `ready` or `dropped` yourself.
- Establish the available repository state, scope, [user and worker identity](work/README.md#identity-registry), and actual local or remote capabilities before acting. Resolve the connected GitHub account against the identity registry when possible; use the confirmed session assignment for shared accounts and ask only when the assignment is missing or conflicting. An account alone does not establish which worker or human acted. Follow [workspace discovery](work/README.md#see-unmerged-work) and the [branch and claim protocol](work/README.md#claim-an-issue). If a required check cannot run in your environment, disclose it and do not assume there is no concurrent work.
- Publish the branch and claim before implementation; re-check the relevant branches and claims after publication. If another worker has claimed the same issue, stop and ask the maintainer. Do not overwrite or release another worker's work.
- Separate observations from proposals and assumptions. Report the checked branch and commit, and what you could not verify. Do not treat GitHub or the local checkout as inherently newer.
- Do not change the repository without explicit authorization through a maintainer-approved work item or direct maintainer instruction. Do not silently synchronize or clean another worker's state.
- Verify the harness can create [signed commits](README.md#commit-signing) before committing. Use the authorized signing identity and check GitHub verification for the complete PR commit range before declaring it ready. If signing is unavailable, report the blocker and request a signing handoff instead of claiming verification or bypassing protection.
- Finish assigned work with a PR and open it without asking. [Link the issue at a commit SHA](work/README.md#issue-link). Never merge without human approval.
- After the merge, [pull, rebuild and restart the affected workers](work/README.md#after-the-merge).
- Before opening or reviewing a PR, use the [pull request review protocol](work/README.md#pull-request-review) and [PR template](.github/pull_request_template.md). Identify the exact reviewed commit, record only checks actually performed, and distinguish your own review from an independent review and a human decision. Never claim human approval on another person's behalf or mark unchecked work as passed.
- Apply the [versioning and release contract](README.md#versioning-and-releases). Record per-component release impact, breaking changes and release-note fragment links or gaps in the PR; follow the shared fragment convention. Never initiate publication without the required human approval.

## Source of truth

Edit tracked sources only:

- `blueprints/<app>/` for generated app identity, `app.rs`, env and crate dependencies
- `crates/` for shared Rust
- `packages/` for frontend sources
- `work/` for issues
- `xtask/`, `justfile` and root workspace files for tooling

`apps/` is generated. Follow [`apps/README.md`](apps/README.md). After a blueprint or crate change, run `just generate <app>`.

`herd.yml` is generated from the blueprint `APP_URL`. Do not commit it.

`Cargo.lock` is tracked. `pnpm-lock.yaml` is committed.

## Commands

Use `just` from the repository root. The command index and target rules are in the [root README](README.md#commands).

## App and crate rules

- Generated apps start with Laravel Rust's `app::configure().run()`.
- Keep `just` and `xtask` in the development workspace. Installed apps must run independently of the monorepo.
- Put composition in blueprint `app.rs`. Laravel Rust does not auto-register crate providers.
- Name UI packages in `[package.metadata.moox]` as described in [`crates/README.md`](crates/README.md).
- Keep frontend sources in `packages/<name>`, not inside crates.
- [`moox-test`](crates/moox-test/README.md) is the current fullstack reference.

When working inside a generated Laravel app, follow that app's `AGENTS.md` and the version-matched Laravel Rust docs. Change the blueprint if the generated file would be overwritten.

## Status

[`STATUS.md`](STATUS.md) is the generated index of open issues. Read it before planning work, use the [priority definitions](work/README.md#priorities), and open only the files that matter for your scope.

Never edit it by hand. When work closes or opens a gap, update or add the issue in [`work/issues/`](work/README.md#issues) in the same change, then run `just status` and `just work-check`. What works today belongs in the README of the component. Do not leave gaps only in chat, a canvas or a local note.

## Do not

- Commit generated apps, `herd.yml`, `.env`, persistent app data or build output
- Edit `apps/<app>/src` as the lasting fix
- Document a second architecture beside `README.md`. Issues in `work/` hold intent and reasoning, never the operating contract
- Edit [`STATUS.md`](STATUS.md) by hand or leave it stale
