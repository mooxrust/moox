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

Icons, fonts, themes and layouts must be addable and switchable without compiling a crate. Catalog crates know what exists and load packs at runtime. Media assets may arrive through the same loader and must then be imported into the Media Library.

## Done when

- The issue records the catalog-crate and pack-loader contract for icons, fonts, themes and layouts.
- Media assets may use the loader and are imported into the Media Library before use.
- The related icon, font, theme and layout issues can depend on this contract.
