---
id: wlhjb
title: Create the first icon, font, theme and layout packs
type: feature
status: open
priority: 2
scope:
- moox/moox-components
affects:
- moox/moox-icons
- moox/moox-fonts
- moox/moox-admin
- moox/moox-theme
- moox/moox-web
- moox/moox-test
- repo/docs
parent: yh0iy
blocked_by:
- pcau7
assignee: null
github: null
---

# Create the first icon, font, theme and layout packs

## Description

After the [pack format](components_define-the-pack-format_pcau7.md), build two or three packs of each kind: icon, font, theme and layout. Demo packs come later in [axvbh](demo_activate-demo-packs-as-complete-starter-sites_axvbh.md).

The packs follow the format, need no npm and no rebuild, and can ship beside an app. Catalog crates do not have to consume them yet. Use starts in [juxgf](icons_use-shipped-icon-packs-in-admin-web-and-mail_juxgf.md), [f9d8f](fonts_use-shipped-font-packs-in-admin-and-web_f9d8f.md), [syytf](theme_use-shipped-theme-packs-for-admin-and-website_syytf.md) and [gz1si](web_use-shipped-layout-packs-for-website-pages_gz1si.md).

## Proposed first packs

These names are proposals, not decided:

- Icons: Lucide, plus one or two other common sets such as Heroicons or Tabler.
- Fonts: IBM Plex Sans, which is already compiled into `moox-components`, plus one or two other families.
- Themes: the current default token set, plus one named alternative such as Catppuccin or Tokyo Night.
- Layouts: one default website layout, plus one or two variants.

[Moox Packer](../inbox/generate-packs-with-moox-packer_e5kg4.md) later generates packs. Whether the first packs wait for it is open.

Iconify and Fontsource may supply original files. The shipped pack is the Moox archive, not an npm package.

## Open

- Whether the first packs are built by hand or with Moox Packer. Proposal: by hand, so the format is proven before a tool depends on it.
- Which exact packs belong to the first preselection, and who maintains it.
- How the preselection ships beside the binary.
- Whether the first theme packs include a font and icon reference, or only CSS variables.
- Whether to start with one theme pack that is used in admin and website before building the others. Proposal: yes, because it proves the format early.

## Done when

- Two or three icon packs, font packs, theme packs and layout packs exist and validate against the pack format.
- Each pack carries its license and manifest. Each layout pack carries its finished CSS.
- The packs can ship beside an app without compiling a crate.
- Demo packs are not part of this issue.
