---
id: syytf
title: Use shipped theme packs for admin and website
type: feature
status: open
priority: 2
scope:
- moox/moox-theme
affects:
- moox/moox-components
- moox/moox-admin
- moox/moox-web
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- wlhjb
assignee: null
github: null
---

# Use shipped theme packs for admin and website

## Description

After the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) exist, shipped theme packs supply the default CSS variables. Admin and website load the active pack as CSS. Finished components read tokens. Catppuccin, Tokyo Night or a custom theme can later set the same variables.

The current default lives in `crates/moox-components/assets/variables.css`. This issue loads that default, or its pack successor, as CSS rather than as hardcoded colours.

Platform and tenant overrides in the database stay in [ftxjg](admin_themes_ftxjg.md). The pack is the starting point. The database holds the differences.

## Open

- Whether a theme pack may also name a font pack and an icon pack.
- Whether admin and website must switch together in this first slice.
- How a missing variable falls back to the default pack.

## Done when

- Admin and website load the active theme pack as CSS variables, not as hardcoded colours.
- Switching the active theme pack changes both surfaces without a rebuild.
- Tenant overrides in [ftxjg](admin_themes_ftxjg.md) remain a later layer on top of the pack.
- A second shipped theme pack can replace the default without a rebuild.
