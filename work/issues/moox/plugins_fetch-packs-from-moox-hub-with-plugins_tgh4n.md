---
id: tgh4n
title: Fetch packs from Moox Hub with Plugins
type: feature
status: open
priority: 4
scope:
- moox/moox-plugins
affects:
- moox/moox-hub
- moox/moox-admin
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- m1lxq
- pezsz
assignee: null
github: null
---

# Fetch packs from Moox Hub with Plugins

## Description

When the app can reach moox.org, Plugins installs a pack from the Hub. When that access is blocked, the same pack is installed by manual download and upload, as in [m1lxq](plugins_load-and-upload-packs-with-moox-plugins_m1lxq.md).

This is the default install path recorded on [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md). It waits until Plugins can load a pack and Hub can serve one.

## Open

- How Plugins authenticates or simply downloads a public archive.
- How a failed Hub request is shown to a Super-Admin.
- Whether Plugins checks the Hub checksum against the pack manifest.

## Done when

- Plugins can install a listed pack from moox.org without a rebuild.
- If Hub access fails, the UI or docs point to manual download and upload.
- A Hub pack and a manually uploaded pack of the same version behave the same.
- Fetching a pack does not apply it. Use stays a separate step.
