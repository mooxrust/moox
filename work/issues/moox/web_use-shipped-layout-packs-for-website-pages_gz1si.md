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

Shipped layout packs supply MiniJinja website layouts. moox-web renders the active layout without compiling a new crate. Admin layout packs stay open until the concept review decides whether they exist.

## Done when

- moox-web renders a website page through the active shipped layout pack.
- Switching the active layout pack changes the website without a rebuild.
- Views from a layout pack are loaded from storage, with cache behaviour documented.
