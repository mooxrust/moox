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

moox-plugins is the optional loader. It stores packs from a local path or a manual upload into app storage. Super-Admin config can enable or disable installing packs, packages and crates. Without Plugins, write access or install permission, only shipped packs work.

## Done when

- A Super-Admin can upload a valid pack archive and the catalog lists it without a rebuild.
- An invalid pack is rejected and does not replace a working pack.
- With Plugins absent, read-only, or pack install disabled, only shipped packs are available.
- Package and crate install remain separate and require a rebuild.
