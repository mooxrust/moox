---
id: y9huf
title: Build the shared UI foundation for admin and web
type: feature
status: done
priority: 2
scope: [moox/moox-components]
affects: [moox/moox-admin, moox/moox-web, moox/moox-test, moox/moox-webshell, repo/xtask, repo/npm, repo/docs, repo/rust]
parent:
blocked_by: []
assignee: alf_grok_moox-components_ui-foundation
github:
---

# Build the shared UI foundation for admin and web

## Description

Admin and website need the same basic building blocks, so no crate or package builds its own buttons, inputs, dialogs or layouts. This is iteration 1 of 4. It delivers the architecture, a first component set and the delivery path. It does not finish every later component.

`moox-components` defines the admin and web components, the shared CSS variables and an optional alignment contract. The packages implement the components independently:

| Package | Crate that delivers it | Technology | Used by |
| --- | --- | --- | --- |
| `moox-admin` | `moox-admin` | React, shadcn/ui | Every crate with an admin UI |
| `moox-web` | `moox-web` | Basecoat, HTML through MiniJinja | Website pages and rendered blocks |

Both sides share one set of CSS variables for colors, font, radii, spacing and shadows. A theme can therefore apply to admin and website.

A developer may use the components without the alignment contract. Whether Moox itself uses the contract for website pages and blocks is not decided.

## Iterations

| Iteration | Priority | Issue |
| --- | --- | --- |
| 1 | P2 | Shared UI foundation, this issue |
| 2 | P3 | [Admin shell and layouts](admin_shared-ui_karc4.md) |
| 3 | P4 | [Website templates and content pages](theme_website-pages_k4k1j.md) |
| 4 | P5 | [Block editor](blocks_editor_rjrpd.md) |

## Decided by the maintainer

- `moox-components` defines the components for admin and web and offers the alignment contract. Using that contract is optional for developers.
- The packages are `moox-admin` and `moox-web`. They implement the components independently.
- `moox-admin` delivers the admin UI. Every crate with an admin UI uses it.
- `moox-web` delivers the web UI. It connects themes, the website API and routing, and it supports several themes.
- Layouts, navigation and page templates belong to the admin and the website. Components and layouts are implemented only in these central places, never in a product crate or its package.
- The admin uses shadcn/ui, the website uses Basecoat.
- This issue delivers the architecture. Completing every component is later work.
- The [admin board](../../../design/admin-panel/README.md) is the visual reference. Order screens and the current Jobs UI are the starting point. Other screens are orientation.
- Admin and web components are compared in a local diff storybook at `/admin/components/compare` in `moox-test`.
- The comparison is visual for people and automatic as a pixel diff.
- The pixel diff marks visible differences between admin and web. It does not require the two implementations to be pixel-identical and does not fail the check.
- A regression diff compares each side with its own stored baseline and fails when that side changes unintentionally.

Carried over from the [earlier proposal](https://github.com/mooxrust/moox/blob/1af0d0b/work/issues/moox/admin_shared-ui_karc4.md):

- The browser loads the shared admin UI once per app from `moox-admin`. It is not built into every package.
- Every package still runs on its own, without a separate shell application.

## Rules

- Components that exist on both sides share their name and variants. A component needs no counterpart, for example a large data table.
- The alignment contract records that shared naming. It does not force a consumer to use it.
- Components know no data, API, users or tenants. `moox-components` depends on no other Moox crate.
- A website never loads React because of this work.
- shadcn/ui code is copied into `moox-admin` only.
- Product crates and their packages do not implement their own versions of a central component or layout.

## First set

The first set proves the architecture. Later issues add the remaining components.

- **Admin:** button, input, select, checkbox, badge, card, table, dialog, menu, toast, and loading, empty and error states.
- **Web:** button, input and card, to prove early that the shared variables carry both sides.

## Known traps

These results come from experiments outside the repository, described in the [earlier proposal](https://github.com/mooxrust/moox/blob/1af0d0b/work/issues/moox/admin_shared-ui_karc4.md) and the [theme proposal](admin_themes_ftxjg.md):

- The classes of the shared admin UI need their own prefix. Tailwind then renames `--spacing`, which must be connected explicitly.
- `--muted` is a text color in Jobs and a background color in the shared format.
- `--success` and `--warning` are missing in the shadcn format and must be added.
- Shared delivery through an import map was tested without a Laravel Rust app. Prove it in one first. If it fails, building the UI into each package is the way back.

## Open

- Whether Moox uses the alignment contract for website pages and blocks.

## Implementation notes

- The website package builds CSS with the existing Vite+ and Tailwind workspace. Basecoat `nova` supplies the web components.
- The admin overview is `/admin/components`. The website proof page is `/site`.
- Isolated preview cells are `/admin/components/preview` and `/site/preview`.
- `/admin/components/variables.css` and `/site/variables.css` serve the shared variables. In the local workspace they read the source file, so changing one variable updates both sides without a rebuild.
- `?primary=` overrides `--primary` and a contrasting `--primary-foreground` on both pages without rebuilding the component sources.
- Catalog and proof pages are available in the local and testing environments. The variable and theme stylesheets stay available for app pages.
- `just components-diff` captures the preview cells, writes the admin/web overlay and checks each side against its baseline. It runs locally against a started `moox-test` and Chrome.

## Done when

- `moox-components` defines the first component set, the shared variables and the optional alignment contract.
- `moox-admin` implements the admin components and delivers them. `moox-test` uses them, and its page loads them once from `moox-admin`.
- `moox-web` implements the web components and delivers them. A server-rendered page shows them without React.
- Changing one variable changes both sides without a rebuild.
- The first set is shown in a local overview with its variants and states, in light and dark.
- Keyboard use, visible focus and contrast are checked for the first set.
- A check reports packages that build their own version of an existing central component.
- The README of `moox-components` explains definition, contract, use and extension.
