---
id: uw800
title: Provide self-hosted fonts with access to the full catalog
type: feature
status: open
priority: 2
scope:
- moox/moox-fonts
affects:
- moox/moox-components
- moox/moox-test
- repo/npm
- repo/docs
parent: yh0iy
blocked_by:
- f9d8f
assignee: null
github: null
---

# Provide self-hosted fonts with access to the full catalog

## Description

Moox Fonts provides the fonts for admin and website. Apps serve them themselves, so no visitor data goes to a font service.

The shipped preselection is used first in [f9d8f](fonts_use-shipped-font-packs-in-admin-and-web_f9d8f.md), under the pack contract in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md). This issue keeps the full catalog, licenses and later installs.

## Decided by the maintainer

- Moox does not use Google Fonts and does not depend on a font API. The source is a FOSS alternative with more fonts than Google.
- The full range of fonts stays reachable. A preselection must not lock it away.

## Source

[Fontsource](https://fontsource.org/docs/getting-started/introduction) matches the description and is the proposed source. The maintainer has not confirmed it yet. It packages open-source fonts as individual npm packages for self-hosting. Its API is optional and was only used here to count the catalog.

## Size of the catalog

Measured on 2026-12-27 from the Fontsource catalog and the `unpackedSize` of the latest npm packages. This is the size on disk of whole packages, not the download of a visitor.

| What | Number | Size |
| --- | --- | --- |
| Font families | 2,899, of which 2,056 from Google Fonts and 843 others | |
| Static packages, all families | 2,898 measured, 1 not found on npm | 3.54 GB, about 190,000 files |
| Variable packages | 802 | 0.79 GB, about 18,000 files |
| Median static package | | about 150 KB |
| Largest static package | `chiron-hei-hk` | 188 MB |

- A few families dominate the size. Large ones are Chinese, Japanese and Korean fonts, for example Noto Sans JP with 36 MB.
- By catalog entry, 2,830 families use OFL-1.1 and 53 use Apache-2.0. The rest use other licenses.

Shipping everything with each app is therefore not practical. The list of all families without the font files is small enough to be searchable.

## Open

- **Preselection and full access.** How do we offer a selection without blocking the rest? Proposal, not decided:
  1. A small curated selection ships with Moox and works offline.
  2. A searchable list of all families ships as metadata only.
  3. Choosing another font fetches its package once on the server and stores it in the app. Visitors only ever load it from the app.
- Which fonts belong to the preselection, and who maintains it.
- How step 3 works on hosting without npm, without outgoing access or with a read-only file system.
- Whether variable fonts are preferred, and which subsets and weights are delivered by default.
- How license texts are delivered with the fonts.
- Whether tenants may choose or upload their own fonts. This touches the [theme proposal](admin_themes_ftxjg.md).
- How the chosen font reaches the shared font variable of the [UI foundation](components_ui-foundation_y9huf.md).
- Whether a later font install is a pack loaded by Plugins, as recorded in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md).

## Done when

- The maintainer has confirmed the font source and the way preselection and full catalog work together, and both are recorded here.
- `moox-test` shows a preselected font and a font from outside the preselection. The browser requests neither from a third party.
- Changing the font changes admin and website through the shared font variable.
- Installed fonts carry their license, and their size on disk and in the browser is recorded.
- The README of `moox-fonts` explains how to choose and add a font.
