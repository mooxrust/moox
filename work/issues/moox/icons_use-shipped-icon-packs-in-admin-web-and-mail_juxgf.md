---
id: juxgf
title: Use shipped icon packs in admin, web and mail
type: feature
status: open
priority: 2
scope:
- moox/moox-icons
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

# Use shipped icon packs in admin, web and mail

## Description

After the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) exist, `moox-icons` reads the shipped icon packs and serves SVG to admin and web and PNG to mail. Switching the active set needs no rebuild.

This issue covers the shipped preselection. The full catalog, searchable metadata and later installs stay in [qf8l7](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md). Loading extra packs through Plugins is [m1lxq](plugins_load-and-upload-packs-with-moox-plugins_m1lxq.md). An app without Plugins still uses the shipped packs.

Shared components keep Moox icon names. Each pack supplies the mapping. A missing icon follows a defined fallback.

## Open

- The fallback when an icon is missing in the active set.
- Whether a page loads only the icons it uses in this first slice, or later with the full catalog.
- How mail templates request PNG from the same pack.

## Done when

- `moox-icons` lists the shipped icon packs and serves the active set without a rebuild.
- Admin and web use SVG from the active pack. Mail uses PNG from the same pack.
- A missing icon follows a defined fallback.
- Switching between two shipped sets needs no component change and no rebuild.
- The browser requests icons from the app, not from a third party.
