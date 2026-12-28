---
id: qf8l7
title: Provide switchable icon sets as separate packages
type: feature
status: open
priority: 2
scope:
- moox/moox-icons
affects:
- moox/moox-components
- moox/moox-test
- repo/npm
- repo/docs
parent: yh0iy
blocked_by:
- juxgf
assignee: null
github: null
---

# Provide switchable icon sets as separate packages

## Description

Moox Icons provides icon sets for admin and website and allows switching between them.

The shipped preselection is used first in [juxgf](icons_use-shipped-icon-packs-in-admin-web-and-mail_juxgf.md), under the pack contract in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md). This issue keeps the full catalog, licenses and later installs.

## Decided by the maintainer

- Every icon set is its own package.
- The icon set can be switched.
- The full range of icons stays reachable. A preselection must not lock it away.

## Source

The source is not decided. [Iconify](https://iconify.design/) is the proposed one, as the largest collection found so far. Other collections were not compared systematically. It already publishes each set as its own npm package, `@iconify-json/<set>`, with the icons as SVG data in JSON. Its public API is not needed.

The admin uses shadcn/ui, whose icon set is [Lucide](https://lucide.dev/). It is also available there.

## Size of the catalog

Measured on 2026-12-27 from the Iconify collection list and the `unpackedSize` of the latest npm packages. This is the size on disk of whole packages, not the download of a visitor.

| What | Number | Size |
| --- | --- | --- |
| Icon sets | 296, of which 16 marked hidden | 0.85 GB as single packages |
| Icons | 626,980 | |
| Median set | | about 720 KB |
| Largest set | `fluent-emoji` | 103 MB |
| Lucide | | 0.7 MB |
| Heroicons | | 0.6 MB |
| Tabler | | 2.4 MB |
| Phosphor | | 4.6 MB |
| Material Symbols | | 9.0 MB |

- Common interface sets are small. Emoji sets are among the largest.
- Licenses differ per set. Most use MIT (158), CC-BY-4.0 (59) or Apache-2.0 (33). Some use GPL or share-alike licenses, and one excludes commercial use (CC-BY-NC-4.0).

## Open

- **Preselection and full access.** How do we offer a selection without blocking the rest? Proposal, not decided:
  1. One default set, for example Lucide, ships with Moox and works offline.
  2. A searchable list of all sets ships as metadata only.
  3. Choosing another set installs its package once on the server. Pages only load the icons they use.
- Which source is used, and whether Moox wraps its packages or uses them directly.
- What switching means. Icon names differ between sets, so shared components need Moox names such as `delete` with a mapping per set, and a rule for missing icons.
- Whether switching works at runtime or needs a build, and whether it applies to admin, website or both.
- Whether single icons from other sets may be mixed with the active set.
- Which licenses are allowed, and how attribution is shown for sets that require it.
- How step 3 works on hosting without npm, without outgoing access or with a read-only file system.
- How the block editor and the [admin navigation](admin_shared-ui_karc4.md) pick icons.
- Whether the earlier decision that every icon set is its own package now means a pack. Proposal: yes, as recorded in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md).

## Done when

- The maintainer has decided the source of the icon sets and the way preselection and full catalog work together, and both are recorded here.
- `moox-test` switches between two icon sets, each installed as its own package, without changes to the components.
- An icon missing in the active set has a defined fallback, covered by a test.
- A page loads only the icons it uses and requests none from a third party.
- Installed sets carry their license, and required attribution is shown.
- The README of `moox-icons` explains how to switch and add a set.
