---
id: rjrpd
title: Build the block editor with Gutenberg
type: feature
status: open
priority: 5
scope: [moox/moox-blocks]
affects: [moox/moox-components, moox/moox-admin, moox/moox-theme, moox/moox-test, repo/npm, repo/docs]
parent:
blocked_by: [karc4, k4k1j, fb02j]
assignee:
github:
---

# Build the block editor with Gutenberg

## Description

Iteration 4 after the [admin shell](admin_shared-ui_karc4.md) and the [website templates](theme_website-pages_k4k1j.md). Editors write content in Gutenberg inside the admin.

The editor needs both sides of the [shared UI foundation](components_ui-foundation_y9huf.md). Its surroundings are React and belong to the admin. The content is rendered with the web components.

- Gutenberg brings its own controls. Match their appearance through the shared variables instead of replacing them.
- The editor shows content with the styles of the website, isolated from the styles of the admin.
- Blocks are described and stored through the [block definition](api_blocks_fb02j.md). Content is a JSON tree, not WordPress HTML.

## Open

- Which blocks belong to the first set.
- The Gutenberg packages are licensed under GPL-2.0-or-later. The licence review from the [block definition](api_blocks_fb02j.md) must be finished before the first release.

## Done when

- An editor creates, changes and saves a page in `moox-test`, and the website shows it.
- Editor and website show the same block alike in a visual comparison.
- Content from an earlier block version can still be opened and saved.
