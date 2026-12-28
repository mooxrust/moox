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

Shipped theme packs supply the default CSS variables. Admin and website load the active pack as CSS so Catppuccin, Tokyo Night or a custom theme can later set the same variables.

## Done when

- Admin and website load the active theme pack as CSS variables, not as hardcoded colours.
- Switching the active theme pack changes both surfaces without a rebuild.
- Tenant overrides in ftxjg remain a later layer on top of the pack.
