---
id: yh0iy
title: Load icons, fonts, themes and layouts without compiling
type: feature
status: open
priority: 2
scope:
- moox/moox-components
affects:
- moox/moox-icons
- moox/moox-fonts
- moox/moox-admin
- moox/moox-theme
- moox/moox-web
- moox/moox-test
- repo/docs
parent: null
blocked_by: []
assignee: null
github: null
---

# Load icons, fonts, themes and layouts without compiling

## Description

Icons, fonts, themes and layouts are needed by admin and website. Shipping each new set, family, theme or layout as its own crate would force a rebuild of the app. Moox wants to avoid that compile step.

This issue records the shared contract. Catalog crates know what exists and load packs at runtime. The files themselves are packs, not crates. [Moox Icons](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md), [Moox Fonts](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md), [admin themes](admin_themes_ftxjg.md) and [website layouts](theme_website-pages_k4k1j.md) use this contract.

Media assets may arrive through the same loader. They are not used from the pack store. They must be imported into the Media Library first.

This issue records the foundation. It does not implement the loader.

## Current state

Observed on `main` at `bcabe82`:

- Admin and website bundles are compiled into the crate with `laravel::embed!("…/dist")`.
- IBM Plex Sans is compiled into `moox-components` with `include_bytes!`.
- Crate views are registered with `laravel::embed!("resources/views")`.
- Shared CSS variables are already served at request time. A variable change does not need a rebuild.

Laravel Rust can already serve files from a storage disk and can register a view namespace from a directory. App views are read at runtime. Outside debug mode, rendered views stay cached until the application restarts. Package views in this repository are embedded today.

The fonts and icons issues already record that the full catalogs are too large to ship with every app, and that a preselection must not lock away the rest.

## Decided by the maintainer

- Icons, fonts, themes and layouts must be addable and switchable without compiling a crate.
- A catalog crate knows which items exist and can load them. The SVG, PNG, font, CSS and HTML files are not delivered as crates.
- Media assets may come through the same loader. They must then be imported into the Media Library.
- The existing decisions on [icons](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md), [fonts](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md), [admin themes](admin_themes_ftxjg.md) and [website pages](theme_website-pages_k4k1j.md) stay in force.

## Proposed contract

This section is a proposal, not an approved implementation.

### Catalog crate and pack

| Layer | Owns | Needs a compile |
| --- | --- | --- |
| Catalog crate | Names, metadata, licenses, active choice, fallback, delivery | Only when the loader itself changes |
| Pack | SVG, PNG, WOFF2, CSS variables, HTML or Jinja, media files | No |
| App storage | Installed packs, cache, license texts | No |

A pack is a versioned directory or archive with a manifest and files. Iconify, Fontsource or npm may be the upstream source. An installed app does not need pnpm. The loader fetches a pack once, checks hash and license, stores it in the app and serves it from the app. Visitors never load these files from a third party.

A small preselection can ship as packs beside the binary. The full catalog ships as metadata and stays searchable.

One shared loader installs, verifies, caches and serves packs. Each catalog crate keeps its own rules.

### Icons

`moox-icons` knows the sets and the Moox icon names. The active set is a mapping plus SVG files. Mail templates use PNG from the same pack. A page loads only the icons it uses. A missing icon follows a fixed fallback.

### Fonts

`moox-fonts` knows the families. The chosen family writes the shared font variable and serves the WOFF2 files. Admin and website use the same variable. Subsets and cuts belong to the pack.

### Themes

A theme pack is mainly CSS variables, with optional extra CSS and references to a font and icon set. Components read tokens. The theme is loaded. Catppuccin, Tokyo Night or a custom theme are packs. Platform and tenant overrides may still live in the database, as sketched in [admin themes](admin_themes_ftxjg.md). The pack is the starting point. The database holds the differences.

### Layouts

`moox-theme` and `moox-web` load HTML or Jinja layouts from a theme directory. A layout change needs no rebuild. Outside debug mode, Laravel may still need a restart or a cache invalidation before a changed template appears. Layouts fill the agreed slots, partials and components. Foreign packs do not get free Jinja. They need an allowlist.

### Media assets

User uploads belong to the Media Library, with local or S3 storage. Theme media such as a logo may arrive as a pack, then be imported into the Media Library. Icons and fonts are not Media Library items.

## What still needs a build

Without a rebuild:

- Switch a set, font, theme or layout
- Install another pack
- Change a variable or file inside a pack

With a build or release:

- New components or new behavior
- New loader routes or new template functions
- A new variable that no component reads yet

Hosting without write access or without outgoing network access can use only the packs that were shipped with the app. Later loading then needs a prepared pack directory or an installer step.

## Open

- The pack format, manifest fields and versioning.
- Where the shared loader lives: one of the catalog crates, `moox-core`, or a new crate. A new crate needs a scope that a human adds first.
- The storage path and public URL of installed packs.
- How a preselection ships beside the binary.
- How loading works on hosting without npm, without outgoing access or with a read-only file system.
- Whether layout packs and theme packs are one pack or two.
- Whether admin layouts use the same pack contract as website layouts.
- When [icons](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md), [fonts](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md), [admin themes](admin_themes_ftxjg.md) and [website pages](theme_website-pages_k4k1j.md) should list this issue as `blocked_by`.
- Media Library has no scope in [`work/scopes.md`](../../scopes.md) yet.

## Done when

- The catalog-crate and pack-loader contract for icons, fonts, themes and layouts is recorded here, with decided, proposed and open parts separated.
- Media assets may use the loader and are imported into the Media Library before use.
- The related icon, font, theme and layout issues can depend on this contract.
- The open questions that block those issues are decided and recorded here.
