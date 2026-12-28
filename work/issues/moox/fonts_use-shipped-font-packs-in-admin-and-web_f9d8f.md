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

After the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) exist, `moox-fonts` reads the shipped font packs, serves the WOFF2 files from the app and writes the shared font variable for admin and website.

This issue covers the shipped preselection. The full catalog stays in [uw800](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md). Moox does not use a font API. Visitors load fonts from the app.

IBM Plex Sans is compiled into `moox-components` today. This issue moves that family onto a shipped pack, or records why a compiled fallback remains until the pack path works.

## Open

- Which cuts and subsets the first shipped packs include.
- Whether a compiled fallback remains until the pack path is proven.
- How license texts are served with the font files.

## Done when

- `moox-fonts` lists the shipped font packs and serves the active family without a rebuild.
- Changing the font changes admin and website through the shared font variable.
- The browser requests the font from the app, not from a third party.
- Switching between two shipped families needs no rebuild.
