---
id: k4k1j
title: Build website templates and content pages
type: feature
status: open
priority: 4
scope: [moox/moox-theme]
affects: [moox/moox-components, moox/moox-web, moox/moox-test, repo/npm, repo/docs]
parent:
blocked_by: [y9huf, mew9a, gz1si, syytf]
assignee:
github:
---

# Build website templates and content pages

## Description

Iteration 3 after the [shared UI foundation](components_ui-foundation_y9huf.md) and [website routing](web_route-website-requests-through-moox-web_mew9a.md). Provide the templates and content pages of a website, built from the web components and rendered by the server with MiniJinja.

Layouts and theme tokens come from shipped packs, used first in [gz1si](web_use-shipped-layout-packs-for-website-pages_gz1si.md) and [syytf](theme_use-shipped-theme-packs-for-admin-and-website_syytf.md) under the pack contract in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md). This issue builds the typical pages on that path. A layout pack is a complete website template, so the result is the first complete layout pack.

The website stack from the [root README](../../../README.md#frontend-website) names Unpoly, Motion and optional React islands. None of them is wired. This issue replaces the earlier issue that covered only their wiring.

- A theme pack owns the design tokens. A layout pack owns the website templates and partials.
- `moox-web` connects themes, the website API and routing, and supports several themes.
- Layouts for typical pages, such as start page, content page, list and article, with header, footer and navigation.
- Pages work without JavaScript. Unpoly improves them, and islands load only where they are used.
- Templates use the shared variables, so a theme can apply to admin and website.
- Components and layouts are implemented only centrally. A product crate does not add its own buttons, inputs or page layouts.

## Decided by the maintainer

- `moox-theme` owns design, layouts and partials.
- `moox-web` connects theme, API and routing, including later multisite, multi-domain and localization work.

## Open

- How a customer replaces or extends a template.
- Whether Moox uses the optional alignment contract of `moox-components` for website pages and blocks.
- Whether a customer replacement is a layout pack, as recorded in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md).

## Done when

- `moox-test` serves a small website with the typical pages through `moox-web` and one theme.
- Every page works without JavaScript and is enhanced by Unpoly.
- An island loads its code only where it is used.
- Verify keyboard access, contrast and narrow layouts.
