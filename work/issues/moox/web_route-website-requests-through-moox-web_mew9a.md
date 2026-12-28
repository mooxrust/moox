---
id: mew9a
title: Route website requests through Moox Web
type: feature
status: open
priority: 2
scope: [moox/moox-web]
affects: [moox/moox-theme, moox/moox-test, repo/docs]
parent:
blocked_by: [y9huf]
assignee:
github:
---

# Route website requests through Moox Web

## Description

`moox-web` connects themes, the website API and routing, and delivers the web UI. This issue records and later implements the routing contract. Multisite, multi-domain, localization and the page cache are separate issues and still need decisions.

The [website templates](theme_website-pages_k4k1j.md) need a route that can render a page. The [website definition](api_website_eswoq.md) supplies the data.

## Decided by the maintainer

- `moox-web` owns the connection between theme, API and routing.
- A theme pack owns the design tokens. A layout pack owns the website templates and partials. The [pack contract](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md) separates the two.

## Open

- Which paths belong to the website, and which remain reserved for `/admin` and `/api`.
- How a route selects a theme when several themes are installed.
- How a crate registers website routes.
- How routing behaves before multisite, multi-domain and localization exist.
- How a missing page is answered.
- Whether the first routing slice needs the website API, or can render a static proof page.

## Done when

- The open routing questions are recorded.
- `moox-test` serves a server-rendered page through `moox-web` routing.
- The page uses the web components delivered by `moox-web`.
