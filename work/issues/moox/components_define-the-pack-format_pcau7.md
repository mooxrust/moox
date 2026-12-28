---
id: pcau7
title: Define the pack format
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
- moox/moox-plugins
- moox/moox-hub
- repo/docs
parent: yh0iy
blocked_by:
- yh0iy
assignee: null
github: null
---

# Define the pack format

## Description

Define the pack manifest, versioning, kinds and storage contract so the first packs can be built without npm and without a rebuild.

## Done when

- The pack format, manifest fields, kinds and versioning are recorded and implemented as a readable contract.
- A pack can be validated without installing moox-plugins.
- The format covers icon, font, theme, layout and demo packs.
