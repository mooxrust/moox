---
id: a6asq
title: Keep development crates out of production
type: feature
status: open
priority: 4
scope: []
affects: [moox/moox-components, moox/moox-test, repo/xtask, repo/rust, repo/docs]
parent:
blocked_by: []
assignee:
github:
---

# Keep development crates out of production

## Description

Some crates only help while developing Moox. They do not belong in an app that runs in production. A separate Moox Dev app installs them.

## Decided by the maintainer

- Development crates are not installed in production. They belong in a Moox Dev app.
- [Moox Packer](generate-packs-with-moox-packer_e5kg4.md) is a development crate.
- Storybook is a development crate. The whole presentation of components belongs there.
- The maintainer adds the scopes to [`work/scopes.md`](../../scopes.md) when the work starts.

## Current state

- There is no Moox Dev app and no Storybook crate.
- Admin and web components are compared at `/admin/components/compare` in `moox-test`, as recorded in the [shared UI foundation](../moox/components_ui-foundation_y9huf.md).

## Proposed

- The Moox Dev app is a blueprint `moox-dev`.
- A development crate is marked in `[package.metadata.moox]`. A check fails when an app other than Moox Dev or Moox Test depends on one.

## Open

- The names of the scopes. `moox-dev` would be close to the existing `moox-devops`.
- Whether `moox-test` stays the fullstack reference beside Moox Dev, or may also install development crates.
- Whether the comparison of admin and web components is kept at all. The maintainer sees limited use in it, and it still has to be discussed. This includes the view at `/admin/components/compare` and `just components-diff`.
- Which further crates are development crates.
- Which tenancy mode the Moox Dev app uses.

## Done when

- The Moox Dev app exists and installs the development crates.
- No production app depends on a development crate, and a check enforces it.
- Components are presented in Storybook, not in `moox-test`.
- The rule for development crates is documented in the crates README.
- The future of the comparison and the role of `moox-test` are decided, and Storybook has its own issue.
