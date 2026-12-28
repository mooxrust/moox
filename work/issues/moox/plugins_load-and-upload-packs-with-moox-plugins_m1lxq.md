---
id: m1lxq
title: Load and upload packs with Moox Plugins
type: feature
status: open
priority: 2
scope:
- moox/moox-plugins
affects:
- moox/moox-components
- moox/moox-icons
- moox/moox-fonts
- moox/moox-theme
- moox/moox-web
- moox/moox-admin
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- pcau7
assignee: null
github: null
---

# Load and upload packs with Moox Plugins

## Description

After the [pack format](components_define-the-pack-format_pcau7.md) exists, `moox-plugins` is the optional loader. It stores packs from a local path or a manual upload into app storage. Super-Admin config can enable or disable installing packs, packages and crates.

This issue does not fetch from moox.org. That is [tgh4n](plugins_fetch-packs-from-moox-hub-with-plugins_tgh4n.md), after Hub exists. It can proceed in parallel with the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md). An app without Plugins still uses shipped packs.

Loading a pack does not apply it. Use stays in the catalog issues. Package and crate install stay later and require a rebuild.

## Decided by the maintainer

These decisions are recorded on [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md):

- `moox-plugins` does not have to be installed.
- Super-Admin config can enable or disable installing packs, packages or crates.
- Without write access, or without Plugins, the app uses only the packs that were shipped with it.
- Packs do not require a rebuild. Packages and crates do.
- Layouts are checked on import so that no harmful code gets in.
- The importer for the JSON content of demo packs belongs to `moox-plugins`. It is used by [axvbh](demo_activate-demo-packs-as-complete-starter-sites_axvbh.md).

## Open

- The admin UI for upload, or a first CLI or file-drop path. An upload in the admin also needs [login](admin_login_hrug9.md), [permissions](permission_access-control_ycloa.md) and the [admin shell](admin_shared-ui_karc4.md).
- How a loaded pack is listed before a catalog crate can use it.
- Whether uninstall of a loaded pack is in this first slice.

## Done when

- A Super-Admin can upload a valid pack archive and the catalog lists it without a rebuild.
- An invalid pack is rejected and does not replace a working pack. This covers signature, paths, size limits, file types, and unknown functions or variables in a layout.
- With Plugins absent, read-only, or pack install disabled, only shipped packs are available.
- Package and crate install remain separate and require a rebuild.
- Loading a pack does not switch the active icon set, font, theme or layout.
