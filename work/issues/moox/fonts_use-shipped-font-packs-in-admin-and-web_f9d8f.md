---
id: f9d8f
title: Use shipped font packs in admin and web
type: feature
status: open
priority: 2
scope:
- moox/moox-fonts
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

# Use shipped font packs in admin and web

## Description

moox-fonts reads shipped font packs, serves the WOFF2 files from the app and writes the shared font variable for admin and website.

## Done when

- moox-fonts lists the shipped font packs and serves the active family without a rebuild.
- Changing the font changes admin and website through the shared font variable.
- The browser requests the font from the app, not from a third party.
