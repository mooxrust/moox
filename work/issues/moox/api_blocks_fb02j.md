---
id: fb02j
title: Add the block definition and continue API hardening
type: feature
status: open
priority: 5
scope: [moox/moox-api]
affects: [moox/moox-blocks, moox/moox-tenancy, moox/moox-test, repo/docs]
parent:
blocked_by: [f2v0i]
assignee:
github:
---

# Add the block definition and continue API hardening

## Description

Iteration 4 after the [external clients](api_clients_f2v0i.md). Crates get a third definition, the **block definition**, which drives the block editor.

- The editor is Gutenberg. The `moox-blocks` package fills this area of the API.
- Content is stored as a JSON tree of versioned blocks, not as WordPress HTML. The server renders blocks through its own templates and sanitizes inline HTML.
- The block API accepts only signed-in editors with a session and CSRF protection. Headless mode does not open it.

### Protection

- Report unusual behaviour, such as a new address or a sudden rise in requests.
- Repeat the API audit, including the block API.

## Open

- `moox-blocks` has no files yet. Add its implementation issue as a blocker when it exists.
- The Gutenberg packages are licensed under GPL-2.0-or-later. Have the licence of a distribution that contains them reviewed before the first release.

## Done when

- A crate registers a block that can be edited, stored, rendered by the server and read again after a version change.
- Tests reject unknown blocks, unsafe HTML, and access without the right to edit the content.
- Unusual access triggers a notification.
- The repeated audit is done and its findings are resolved.
