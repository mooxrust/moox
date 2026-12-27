---
id: vgbcy
title: Localize Moox website routes and pages
type: feature
status: open
priority: 6
scope: [moox/moox-web]
affects: [moox/moox-theme, moox/moox-test, repo/docs]
parent:
blocked_by: [mew9a]
assignee:
github:
---

# Localize Moox website routes and pages

## Description

`moox-web` routing includes localization. The localization contract is not decided. This issue records the open questions. Implementation waits until those questions are answered.

This is website localization. Admin translations, such as the Jobs UI, stay in their own issues.

## Open

- Where the language comes from: path prefix, domain, cookie, header or a combination.
- Whether routes themselves are translated.
- How a theme provides translated partials and layouts.
- How missing translations fall back.
- How localization interacts with cache keys, domains and several sites.
- Which crate owns translated content: `moox-web`, the content crate, or both.

## Done when

- The open localization questions are recorded.
- A decided localization contract can select language and localized routes.
