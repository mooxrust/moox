---
id: v95o0
title: Show pulled designs in a local gallery
type: feature
status: active
priority: 4
scope:
- repo/xtask
affects:
- repo/docs
parent: null
blocked_by: []
assignee: alf_claude_repo_design-gallery
github: null
---

# Show pulled designs in a local gallery

## Description

The mirrored HTML holds only the content of a screen. Without the base styles of Paraframe it looks broken in a browser, and GitHub shows only its source. `just design-pull` should also build a local gallery, so that one command is enough to fetch and view the screens.

## Done when

- `just design-pull` builds an untracked gallery of the pulled boards and opens it when run in a terminal.
- The gallery lists every screen with title, ID and status, and opens it as a complete page without a server.
- Without Paraframe the command reports the failed pull and still shows the state in the repository.
