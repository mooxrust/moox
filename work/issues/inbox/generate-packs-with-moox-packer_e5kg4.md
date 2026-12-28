---
id: e5kg4
title: Generate packs with Moox Packer
type: feature
status: open
priority: 4
scope: []
affects: [moox/moox-icons, moox/moox-fonts, repo/docs]
parent: yh0iy
blocked_by: [pcau7]
assignee:
github:
---

# Generate packs with Moox Packer

## Description

Packs need a tool that turns source files into a valid pack. Moox Packer is that tool for packs in general, not only for icons and fonts. It writes the [pack format](../moox/components_define-the-pack-format_pcau7.md).

## Decided by the maintainer

- The tool is called Moox Packer and generates packs in general.
- It is a [development crate](keep-development-crates-out-of-production_a6asq.md). It is not installed in production.

## Proposed

- Icon packs from Iconify and font packs from Fontsource, with files, mapping and manifest.
- Theme, layout and demo packs from a local directory.
- A license check that stops when a license is missing or not allowed.
- PNG files for mail generated from the SVG files of an icon pack.
- The same validation as the app uses on import, so a generated pack cannot fail there.

## Open

- The scope. The maintainer adds it to [`work/scopes.md`](../../scopes.md) when the work starts.
- Whether it is a command, a UI in the Moox Dev app, or both.
- Which licenses are allowed.
- Whether it signs packs, or only Moox Hub does.
- How it divides the work with Moox Builder, which covers plugins, and Moox Designer, which covers themes.
- How the finished CSS of a layout pack is compiled during generation.

## Done when

- Moox Packer generates a valid pack of each kind defined by the pack format.
- Every generated pack carries its manifest and license.
- A missing or forbidden license stops the generation.
- No production app depends on the crate.
