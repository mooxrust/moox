---
id: pezsz
title: Provide packs on moox.org with Moox Hub
type: feature
status: open
priority: 2
scope:
- moox/moox-hub
affects:
- moox/moox-plugins
- repo/docs
parent: yh0iy
blocked_by:
- wlhjb
assignee: null
github: null
---

# Provide packs on moox.org with Moox Hub

## Description

After the [first packs](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) exist, `moox-hub` lists and serves versioned pack archives on moox.org. Apps without direct access can still download a pack by hand and upload it through Plugins.

The Hub provides packs. It does not install them into an app. Loading stays with [m1lxq](plugins_load-and-upload-packs-with-moox-plugins_m1lxq.md). Fetching from the Hub is [tgh4n](plugins_fetch-packs-from-moox-hub-with-plugins_tgh4n.md).

`moox-hub` is planned and has no files yet. This issue is the first Hub slice for packs. The package registry stays a later Hub part.

## Open

- Whether the first Hub is a static listing of archives or a small app.
- How versions and licenses are shown on moox.org.
- Whether Hub also lists demo packs before [axvbh](demo_activate-demo-packs-as-complete-starter-sites_axvbh.md).

## Done when

- moox.org lists the first icon, font, theme and layout packs with versions.
- A pack archive can be downloaded from moox.org without an installed app.
- The Hub does not install packs into an app. Loading stays with Plugins.
- A downloaded archive validates against the pack format.
