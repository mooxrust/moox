---
id: odlvc
title: Support multiple websites in one Moox app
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

# Support multiple websites in one Moox app

## Description

`moox-web` supports several themes and is expected to support several websites in one app. The multisite contract is not decided. This issue records the open questions. Implementation waits until those questions are answered.

## Open

- What a site is: a domain, a path prefix, a tenant, or a combination.
- Whether each site chooses its own theme.
- How content, navigation and the website API are separated between sites.
- How multisite relates to tenancy.
- How the admin selects and configures a site.
- What the default is for an app with one website.

## Done when

- The open multisite questions are recorded.
- A decided multisite contract can be implemented without changing the theme format.
