---
id: axvbh
title: Activate demo packs as complete starter sites
type: feature
status: open
priority: 4
scope:
- moox/moox-demo
affects:
- moox/moox-plugins
- moox/moox-icons
- moox/moox-fonts
- moox/moox-theme
- moox/moox-web
- moox/moox-admin
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- juxgf
- f9d8f
- syytf
- gz1si
- m1lxq
assignee: null
github: null
---

# Activate demo packs as complete starter sites

## Description

A demo pack is a complete starter site, similar to a WordPress theme. It is not a fifth name for a theme. Theme already names the design tokens and website design.

This issue waits until shipped icon, font, theme and layout packs can be used, and until Plugins can load a pack. Hub fetch is useful later, but a demo pack can also be uploaded by hand.

Loading a demo pack only makes it available. Activating it:

1. Checks that the required font, icon set, theme and layout packs are present
2. Imports its assets into Moox Media
3. Imports its JSON content after a check for data that would be overwritten
4. Renders the pages again and renews the cache

User uploads stay in Moox Media. Icons and fonts are not Media Library items.

## Decided by the maintainer

- Demo content is JSON, not SQL and not compiled Rust. SQL from a foreign pack could change or delete anything, and conflicts could not be checked reliably.
- The importer belongs to `moox-plugins`. Before writing, it checks which data would be overwritten. Activating a demo therefore needs `moox-plugins`, also for a shipped demo pack.
- Activation needs no frontend build.

## Open

- Media Library has no scope in [`work/scopes.md`](../../scopes.md) yet. Import cannot be implemented until that scope exists or a human extends `affects`.
- What happens on a conflict: skip, overwrite or cancel, and who decides.
- Which crates receive the content. Pages have no crate yet, and [website pages](theme_website-pages_k4k1j.md) may have to come first.
- Whether media assets become a pack kind of their own, as proposed on [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md).
- Whether the first demo pack is part of this issue or a later content issue.
- Whether Hub lists demo packs in this slice.

## Done when

- Loading a demo pack does not import media or content and does not change the website.
- Activating a demo pack requires the named font, icon, theme and layout packs, then imports assets and JSON content and renders the pages again.
- Existing data that would be overwritten is reported before anything is written.
- User uploads stay in Moox Media. Icons and fonts are not Media Library items.
- A missing required pack blocks activation and leaves the current site unchanged.
