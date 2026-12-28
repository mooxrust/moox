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
- moox/moox-demo
- repo/docs
parent: yh0iy
blocked_by:
- yh0iy
assignee: null
github: null
---

# Define the pack format

## Description

This is the first implementation step after the [pack contract](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md). It defines the pack manifest, versioning, kinds, validation and storage contract so the first packs can be built without npm and without a rebuild.

A pack is a versioned directory or archive with a manifest and files. Icon, font, theme, layout and demo packs share one format. Catalog crates later read the files. `moox-plugins` later loads and stores them. This issue does not build those crates.

## Proposed

The maintainer decided on [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md):

- Layout packs and theme packs are separate kinds. A layout pack is a complete website template with finished CSS.
- Demo content is JSON.
- The format covers trust: signature from the Hub, a rule for unsigned uploads, protection against paths outside the pack, size limits when unpacking, and sanitizing of SVG and CSS.

These points are proposals until the concept review decides them:

- One manifest schema for all five kinds, with an extensible `kind` field.
- Semantic versions, a pack id, a license field and a file list with checksums.
- A directory layout that can be zipped for Hub download and Plugins upload.
- Validation that an installed app can run without `moox-plugins`.
- A storage disk, local or S3-compatible, as media uses it, and a public URL pattern for loaded files. Paths contain id and version and never change.
- The page types a layout pack provides and the data each one receives.
- Demo packs name the required font, icon, theme and layout packs by id and version.

## Open

- Whether a pack is a directory, a zip, or both.
- Exact manifest fields, checksum algorithm and signature method. A checksum in the manifest detects damage, not forgery.
- What happens with an unsigned upload.
- The size limits, and the allowed file types per kind.
- Storage path and public URL of shipped and loaded packs.
- Which crate reads and validates packs. See the proposal for `moox-packs` on [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md).
- How a pack declares compatibility with a Moox version.

## Done when

- The pack format, manifest fields, kinds and versioning are recorded and implemented as a readable contract.
- A pack can be validated without installing `moox-plugins`.
- The format covers icon, font, theme, layout and demo packs.
- The storage path and public URL of a pack are recorded.
- Tests reject a wrong signature, a path outside the pack, an archive over the size limits and unsafe SVG or CSS.
- The page types and data of a layout pack and the JSON content of a demo pack are recorded.
- npm and pnpm are not required to build or validate a pack.
