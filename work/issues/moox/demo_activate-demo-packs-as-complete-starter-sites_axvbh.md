---
id: axvbh
title: Activate demo packs as complete starter sites
type: feature
status: open
priority: 4
scope:
- moox/moox-demo
affects:
- moox/moox-plugins
- moox/moox-icons
- moox/moox-fonts
- moox/moox-theme
- moox/moox-web
- moox/moox-admin
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- juxgf
- f9d8f
- syytf
- gz1si
- m1lxq
assignee: null
github: null
---

# Activate demo packs as complete starter sites

## Description

A demo pack is a complete starter site. Loading it only makes it available. Activating it checks the required font, icon, theme and layout packs, imports assets into Moox Media, runs the seeder and rebuilds the frontend. Media Library has no scope yet.

## Done when

- Loading a demo pack does not import media, seed content or rebuild the frontend.
- Activating a demo pack requires the named font, icon, theme and layout packs, then imports assets, runs the seeder and rebuilds the frontend.
- User uploads stay in Moox Media. Icons and fonts are not Media Library items.
