---
id: y9huf
title: Build the shared UI foundation for admin and web
type: feature
status: open
priority: 2
scope: [moox/moox-components]
affects: [moox/moox-test, moox/moox-webshell, repo/xtask, repo/npm, repo/docs]
parent:
blocked_by: []
assignee:
github:
---

# Build the shared UI foundation for admin and web

## Description

Admin and website need the same basic building blocks, so no package builds its own buttons, inputs and dialogs. This is iteration 1 of 4.

The foundation is one crate, `moox-components`, with two frontend packages:

| Package | Technology | Used by |
| --- | --- | --- |
| Admin | React, shadcn/ui | Admin shell, admin pages, controls of the block editor |
| Web | Basecoat, HTML through MiniJinja | Website templates, rendered blocks |

Both share one set of CSS variables for colors, font, radii, spacing and shadows. A theme can therefore apply to both sides.

## Iterations

| Iteration | Priority | Issue |
| --- | --- | --- |
| 1 | P2 | Shared UI foundation, this issue |
| 2 | P3 | [Admin shell and layouts](admin_shared-ui_karc4.md) |
| 3 | P4 | [Website templates and content pages](theme_website-pages_k4k1j.md) |
| 4 | P5 | [Block editor](blocks_editor_rjrpd.md) |

## Decided by the maintainer

- Building blocks belong here. Layouts, navigation and page templates belong to the admin and the website. This replaces the earlier plan to keep components and layouts together in `moox-admin`.
- The admin uses shadcn/ui, the website uses Basecoat.

Carried over from the [earlier proposal](https://github.com/mooxrust/moox/blob/1af0d0b/work/issues/moox/admin_shared-ui_karc4.md):

- The browser loads the shared admin UI once per app from its crate. It is not built into every package.
- Every package still runs on its own, without a separate shell application.

## Rules

- Components that exist on both sides share their name and variants. A component needs no counterpart, for example a large data table.
- Components know no data, API, users or tenants. They depend on no other Moox crate.
- A website never loads React because of this crate.
- shadcn/ui code is copied into this place only.

## First set

- **Admin:** button, input, select, checkbox, badge, card, table, dialog, menu, toast, and loading, empty and error states.
- **Web:** button, input and card, to prove early that the shared variables carry both sides.

The [admin board](../../../design/admin-panel/README.md) is the visual reference. Only screens marked `binding` count, and none is marked yet.

## Known traps

These results come from experiments outside the repository, described in the [earlier proposal](https://github.com/mooxrust/moox/blob/1af0d0b/work/issues/moox/admin_shared-ui_karc4.md) and the [theme proposal](admin_themes_ftxjg.md):

- The classes of the shared admin UI need their own prefix. Tailwind then renames `--spacing`, which must be connected explicitly.
- `--muted` is a text color in Jobs and a background color in the shared format.
- `--success` and `--warning` are missing in the shadcn format and must be added.
- Shared delivery through an import map was tested without a Laravel Rust app. Prove it in one first. If it fails, building the UI into each package is the way back.

## Open

- How the CSS of the website is built. The website asset toolchain is not decided.
- The names of the two packages.

## Done when

- `moox-test` uses the admin components, and its page loads them once from the crate.
- A server-rendered page shows the web components without React.
- Changing one variable changes both sides without a rebuild.
- Every component is shown in a local overview with all variants and states, in light and dark.
- Keyboard use, visible focus and contrast are checked for every component.
- A check reports packages that build their own version of an existing component.
- The README of `moox-components` explains use and extension.
