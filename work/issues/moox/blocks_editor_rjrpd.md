---
id: rjrpd
title: Build the block editor with Gutenberg
type: feature
status: open
priority: 5
scope: [moox/moox-blocks]
affects: [moox/moox-components, moox/moox-admin, moox/moox-theme, moox/moox-pages, moox/moox-test, repo/npm, repo/docs]
parent:
blocked_by: [karc4, k4k1j, fb02j]
assignee:
github:
---

# Build the block editor with Gutenberg

## Description

Iteration 4 after the [admin shell](admin_shared-ui_karc4.md) and the [website templates](theme_website-pages_k4k1j.md). Editors write content in Gutenberg inside the admin.

The editor needs both sides of the [shared UI foundation](components_ui-foundation_y9huf.md). Its surroundings are React and belong to the admin. The content is rendered with the web components. Whether Moox uses the optional alignment contract for that pairing is not decided.

- Gutenberg brings its own controls. Match their appearance through the shared variables instead of replacing them.
- The editor shows content with the styles of the website, isolated from the styles of the admin.
- The available blocks come from the [block definition](api_blocks_fb02j.md).
- Content is a JSON tree, not WordPress HTML. The editor loads and saves it through the admin API of the crate that owns it, such as Moox Pages.

## Open

- Some parts of Gutenberg expect the WordPress API. Either the editor does without them, or the [block API](api_blocks_fb02j.md) follows WordPress where needed.
- Which blocks belong to the first set.
- The Gutenberg packages are licensed under GPL-2.0-or-later. The licence review from the [block definition](api_blocks_fb02j.md) must be finished before the first release.
- Review finding: the editor saves through the admin API of the owning crate, such as Moox Pages. `moox-pages` is a planned scope and has no issue yet.

## Done when

- An editor creates, changes and saves a page in `moox-test`, and the website shows it.
- Editor and website show the same block alike in a visual comparison.
- Content from an earlier block version can still be opened and saved.
