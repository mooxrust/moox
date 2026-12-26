---
id: fb02j
title: Add the block definition and continue API hardening
type: feature
status: open
priority: 5
scope: [moox/moox-api]
affects: [moox/moox-blocks, moox/moox-pages, moox/moox-tenancy, moox/moox-test, repo/docs]
parent:
blocked_by: [f2v0i]
assignee:
github:
---

# Add the block definition and continue API hardening

## Description

Iteration 4 after the [external clients](api_clients_f2v0i.md). Crates get a third definition, the **block definition**, which drives the block editor.

- The editor is Gutenberg. The `moox-blocks` package fills this area of the API. The [block editor](blocks_editor_rjrpd.md) builds on it.
- The block API describes which blocks exist, with their fields, previews and patterns. It does not store content. Pages and other content are loaded and saved through the admin API of the crate that owns them, such as Moox Pages.
- Without the editor package, the block area stays empty.
- Content is stored as a JSON tree of versioned blocks, not as WordPress HTML. The server renders blocks through its own templates and sanitizes inline HTML.
- The block area has its own [headless switch](api_website_eswoq.md), off by default. Off: it accepts only signed-in editors with a session and CSRF protection. On: it also accepts [clients](api_clients_f2v0i.md) with a token and the matching rights.

### Protection

- Report unusual behaviour, such as a new address or a sudden rise in requests.
- Repeat the API audit, including the block API.

## Open

- The block API uses `/api/blocks`. Whether its paths and formats follow the WordPress API that Gutenberg expects, or whether the editor is connected to our own format, is not decided. The version depends on this.
- The Gutenberg packages are licensed under GPL-2.0-or-later. Have the licence of a distribution that contains them reviewed before the first release.
- Review finding: [the website definition](api_website_eswoq.md) describes the headless switch per API. This issue still describes it as a switch of the block area.
- Review finding: content is saved through the admin API of the owning crate, such as Moox Pages. `moox-pages` is a planned scope and has no issue yet.

## Done when

- A crate registers a block, and the block API describes it. Its content is saved through the admin API of a resource in `moox-test`, rendered by the server and read again after a version change.
- Saving rejects unknown blocks and removes unsafe HTML.
- Tests cover the block area with headless off and on, and reject access without the required right.
- Unusual access triggers a notification.
- The repeated audit is done and its findings are resolved.
