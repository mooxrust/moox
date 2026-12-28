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

moox-icons reads shipped icon packs and serves SVG to admin and web and PNG to mail. Switching the active set needs no rebuild.

## Done when

- moox-icons lists the shipped icon packs and serves the active set without a rebuild.
- Admin and web use SVG from the active pack. Mail uses PNG from the same pack.
- A missing icon follows a defined fallback.
