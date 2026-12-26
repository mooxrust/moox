---
id: k4k1j
title: Build website templates and content pages
type: feature
status: open
priority: 4
scope: [moox/moox-theme]
affects: [moox/moox-components, moox/moox-web, moox/moox-test, repo/npm, repo/docs]
parent:
blocked_by: [y9huf]
assignee:
github:
---

# Build website templates and content pages

## Description

Iteration 3 after the [shared UI foundation](components_ui-foundation_y9huf.md). Provide the templates and content pages of a website, built from the web components and rendered by the server with MiniJinja.

The website stack from the [root README](../../../README.md#frontend-website) names Unpoly, Motion and optional React islands. None of them is wired. This issue replaces the earlier issue that covered only their wiring.

- Layouts for typical pages, such as start page, content page, list and article, with header, footer and navigation.
- Pages work without JavaScript. Unpoly improves them, and islands load only where they are used.
- Templates use the shared variables, so a theme can apply to admin and website.

## Open

- **Moox Web or Moox Theme:** which of the two owns templates, layouts and content pages. The scope is preliminary and must be decided before the issue becomes `ready`.
- How a customer replaces or extends a template.

## Done when

- The split between `moox-web` and `moox-theme` is decided and recorded in [`scopes.md`](../../scopes.md).
- `moox-test` serves a small website with the typical pages.
- Every page works without JavaScript and is enhanced by Unpoly.
- An island loads its code only where it is used.
- Verify keyboard access, contrast and narrow layouts.
