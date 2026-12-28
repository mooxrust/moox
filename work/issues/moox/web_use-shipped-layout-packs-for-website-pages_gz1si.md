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
- mew9a
assignee: null
github: null
---

# Use shipped layout packs for website pages

## Description

After the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) exist, shipped layout packs supply MiniJinja website layouts. `moox-theme` owns the layouts and partials. `moox-web` renders the active layout without compiling a new crate.

This issue is the first use of a layout pack. The typical website pages stay in [k4k1j](theme_website-pages_k4k1j.md) and wait on this path. Admin layouts are not packs. They ship with `moox-admin`.

A page can only be rendered through a layout once [website routing](web_route-website-requests-through-moox-web_mew9a.md) exists.

Outside debug mode, Laravel Rust caches views by name until restart. This issue documents that behaviour for pack templates.

## Decided by the maintainer

- A layout pack is a complete website template and brings its finished CSS.
- Moox Web uses the active layout when it generates the pages in Rust. After a switch it renders the pages again and renews the cache. No frontend build is involved.
- Layouts are checked so that no harmful code can be imported.

## Proposed

- The import check allows only known file types, functions and variables.
- Layouts are rendered in a restricted template environment without functions such as `session()` and `csrf_token()`.
- A Content Security Policy blocks inline JavaScript and foreign servers. JavaScript files are allowed only in signed packs.
- A missing page type falls back to the default layout.

## Open

- Which functions and variables a layout may use.
- Whether immutable paths per pack version avoid a restart outside debug mode. This needs a test.
- Whether the restricted environment is part of this first slice. It is required before the first foreign layout pack.

## Done when

- `moox-web` renders a website page through the active shipped layout pack.
- Switching the active layout pack changes the website without a rebuild.
- Views from a layout pack are loaded from storage, with cache behaviour documented.
- A second shipped layout pack can replace the default without a rebuild. Its CSS comes from the pack.
- After a switch, no page is served with the old layout from the cache.
- A layout with a function or variable that is not allowed is rejected, covered by a test.
