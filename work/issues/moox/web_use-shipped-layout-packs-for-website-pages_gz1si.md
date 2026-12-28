---
id: gz1si
title: Use shipped layout packs for website pages
type: feature
status: open
priority: 2
scope:
- moox/moox-web
affects:
- moox/moox-theme
- moox/moox-components
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- wlhjb
assignee: null
github: null
---

# Use shipped layout packs for website pages

## Description

After the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) exist, shipped layout packs supply MiniJinja website layouts. `moox-theme` owns the layouts and partials. `moox-web` renders the active layout without compiling a new crate.

This issue is the first use of a layout pack. The typical website pages stay in [k4k1j](theme_website-pages_k4k1j.md) and wait on this path. Admin layout packs stay open on [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md) until the concept review decides whether they exist.

Outside debug mode, Laravel may cache rendered views until restart. This issue documents that behaviour for pack templates.

## Open

- Whether foreign layout packs get an allowlist of Jinja functions and slots in this first slice.
- Whether a layout pack change needs a restart outside debug mode.
- How a missing layout falls back to the shipped default.

## Done when

- `moox-web` renders a website page through the active shipped layout pack.
- Switching the active layout pack changes the website without a rebuild.
- Views from a layout pack are loaded from storage, with cache behaviour documented.
- A second shipped layout pack can replace the default without a rebuild.
