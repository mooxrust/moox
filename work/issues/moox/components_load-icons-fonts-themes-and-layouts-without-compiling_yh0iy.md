---
id: yh0iy
title: Load icons, fonts, themes and layouts without compiling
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
- moox/moox-hub
- moox/moox-plugins
- moox/moox-demo
- moox/moox-test
- repo/docs
parent: null
blocked_by: []
assignee: null
github: null
---

# Load icons, fonts, themes and layouts without compiling

## Description

Icons, fonts, themes and layouts are needed by admin and website. Shipping each new set, family, theme or layout as its own crate would force a rebuild of the app. Moox wants to avoid that compile step.

This issue records the shared contract. Packs are files with a manifest, not crates. [Moox Hub](../../scopes.md) provides them on moox.org. [Moox Plugins](../../scopes.md) loads them into an app. After loading, Admin, Web and Mail can use them. Demo packs can also import assets into Moox Media.

[Moox Icons](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md), [Moox Fonts](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md), [admin themes](admin_themes_ftxjg.md) and [website layouts](theme_website-pages_k4k1j.md) use this contract.

This issue records the foundation. It does not implement Hub, Plugins or the catalog crates. Child issues carry the implementation steps.

## Current state

Observed on `main` at `bcabe82`:

- Admin and website bundles are compiled into the crate with `laravel::embed!("…/dist")`.
- IBM Plex Sans is compiled into `moox-components` with `include_bytes!`.
- Crate views are registered with `laravel::embed!("resources/views")`.
- Shared CSS variables are already served at request time. A variable change does not need a rebuild.

Laravel Rust can already serve files from a storage disk and can register a view namespace from a directory. App views are read at runtime. Outside debug mode, rendered views stay cached until the application restarts. Package views in this repository are embedded today.

The fonts and icons issues already record that the full catalogs are too large to ship with every app, and that a preselection must not lock away the rest.

## Decided by the maintainer

- Icons, fonts, themes and layouts must be addable and switchable without compiling a crate.
- Packs are provided on moox.org by the crate `moox-hub`.
- Packs can be loaded later through the crate `moox-plugins`.
- Packs are obtained and installed from moox.org by default. If direct access is blocked, for example by a firewall, the same pack can be downloaded and uploaded by hand.
- `moox-plugins` does not have to be installed. An app can run with the packs that were shipped with it.
- The config of `moox-plugins` can enable or disable installing packs, packages or crates. This is a Super-Admin function.
- A read-only file system is unusual, but conceivable. Without write access, or without `moox-plugins`, the app uses only the packs that were shipped with it.
- `moox-plugins` may later also install packages and crates. Those installs require a rebuild. Packs fundamentally do not require a rebuild.
- A loaded pack is available in Moox. Admin, Web and Mail can use it. Demo packs can import assets into Moox Media.
- Media asset packs are called Demo packs. Theme already names the design tokens and website design. Demo is the name for a complete starter site.
- A Demo pack will later require a font, an icon set, a theme and a layout, and it brings assets and a seeder. Demo packs can create complete websites, similar to WordPress themes.
- Loading a pack does not import media, run a seeder or rebuild the frontend. Those steps happen only when a pack is used or a demo is activated.
- Packs do not need npm. npm stays the frontend build of the Vite packages.
- The existing decisions on [icons](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md), [fonts](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md), [admin themes](admin_themes_ftxjg.md) and [website pages](theme_website-pages_k4k1j.md) stay in force.

## Three steps

| Step | Crate | Result | Rebuild |
| --- | --- | --- | --- |
| Provide | `moox-hub` | Packs are published on moox.org | No |
| Load | `moox-plugins` | Packs are fetched from moox.org, or uploaded by hand, then stored in the app and listed as available | No |
| Use or activate | Catalog crates, Admin, Web, Mail, Media | Pack is applied. Demo activation imports media, runs the seeder and rebuilds the frontend | Frontend rebuild only on use or demo activation |

`moox-plugins` is the later package manager for packs, packages and crates. It is optional. Its config can allow or forbid each of those installs. Only a Super-Admin changes that config. Packages and crates need a rebuild after install. Packs do not.

## Issue map

All issues below stay `open` until a human sets `ready`. The parent groups the work. `blocked_by` is the execution order.

```text
yh0iy  contract (this issue)
  pcau7  pack format                         blocked_by yh0iy
    wlhjb  first icon, font, theme, layout packs   blocked_by pcau7
      juxgf  use shipped icon packs                blocked_by wlhjb
      f9d8f  use shipped font packs                blocked_by wlhjb
      syytf  use shipped theme packs               blocked_by wlhjb
      gz1si  use shipped layout packs              blocked_by wlhjb
      pezsz  Hub lists packs on moox.org           blocked_by wlhjb
    m1lxq  Plugins load and upload                 blocked_by pcau7
      tgh4n  Plugins fetch from Hub                blocked_by m1lxq, pezsz
  axvbh  activate demo packs                       blocked_by juxgf, f9d8f, syytf, gz1si, m1lxq

Existing issues that now wait on this map:
  qf8l7  full icon catalog                         blocked_by juxgf
  uw800  full font catalog                         blocked_by f9d8f
  ftxjg  platform and tenant admin themes          blocked_by y9huf, karc4, syytf
  k4k1j  website templates and content pages       blocked_by y9huf, mew9a, gz1si, syytf
```

## Start here

After the concept review of this issue:

1. Finish [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md) as the recorded contract. A human sets `ready`, then `done` when the remaining contract questions that block the format are decided or moved.
2. Start [pcau7](components_define-the-pack-format_pcau7.md). Nothing else in this map can start before the format exists.
3. After the format: [wlhjb](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md) and [m1lxq](plugins_load-and-upload-packs-with-moox-plugins_m1lxq.md) can proceed in parallel. Shipped packs do not need Plugins. Plugins does not need Hub.
4. After the first packs: the four use issues and [pezsz](hub_provide-packs-on-moox-org-with-moox-hub_pezsz.md).
5. After Plugins and Hub: [tgh4n](plugins_fetch-packs-from-moox-hub-with-plugins_tgh4n.md).
6. Demo packs [axvbh](demo_activate-demo-packs-as-complete-starter-sites_axvbh.md) wait until the four kinds can be used and Plugins can load a pack.

The first sensible implementation start is the pack format. Hub fetch and demo packs are later.

## Proposed contract

This section is a proposal, not an approved implementation.

### Pack

A pack is a versioned directory or archive with a manifest and files. Iconify, Fontsource or another FOSS source may supply the original files. npm is not required to build, load or use a pack. An installed app does not need pnpm. Visitors never load these files from a third party.

| Kind | Contents |
| --- | --- |
| Icon pack | SVG, PNG for mail, mapping, license |
| Font pack | WOFF2, cuts, subsets, license |
| Theme pack | CSS variables, optional extra CSS |
| Layout pack | HTML or Jinja layouts and partials |
| Demo pack | Required font, icon set, theme and layout, plus assets and a seeder |

A small preselection can ship as packs beside the binary. The full catalog ships as metadata and stays searchable.

Catalog crates keep their own rules. `moox-plugins` loads, verifies and stores packs.

The exact manifest, versioning and storage path belong to [pcau7](components_define-the-pack-format_pcau7.md).

### Icons

`moox-icons` knows the sets and the Moox icon names. The active set is a mapping plus SVG files. Mail templates use PNG from the same pack. A page loads only the icons it uses. A missing icon follows a fixed fallback.

Shipped packs are used in [juxgf](icons_use-shipped-icon-packs-in-admin-web-and-mail_juxgf.md). The full catalog stays in [qf8l7](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md).

### Fonts

`moox-fonts` knows the families. The chosen family writes the shared font variable and serves the WOFF2 files. Admin and website use the same variable. Subsets and cuts belong to the pack.

Shipped packs are used in [f9d8f](fonts_use-shipped-font-packs-in-admin-and-web_f9d8f.md). The full catalog stays in [uw800](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md).

### Themes

A theme pack is mainly CSS variables, with optional extra CSS and references to a font and icon set. Components read tokens. The theme is loaded. Catppuccin, Tokyo Night or a custom theme are packs. Platform and tenant overrides may still live in the database, as sketched in [admin themes](admin_themes_ftxjg.md). The pack is the starting point. The database holds the differences.

Shipped theme packs are used in [syytf](theme_use-shipped-theme-packs-for-admin-and-website_syytf.md).

### Layouts

`moox-theme` and `moox-web` load HTML or Jinja layouts from a layout pack. Loading a layout needs no rebuild. Using it follows the use step above. Outside debug mode, Laravel may still need a restart or a cache invalidation before a changed template appears. Layouts fill the agreed slots, partials and components. Foreign packs do not get free Jinja. They need an allowlist.

Shipped website layout packs are used in [gz1si](web_use-shipped-layout-packs-for-website-pages_gz1si.md). Whether admin layouts use the same pack contract stays open.

### Demo packs

A Demo pack is the complete starter, not a fifth name for a theme. Loading it only makes it available. Activating it:

1. Checks that the required font, icon set, theme and layout packs are present
2. Imports its assets into Moox Media
3. Runs its seeder
4. Rebuilds the frontend

User uploads stay in Moox Media. Icons and fonts are not Media Library items.

Demo activation is [axvbh](demo_activate-demo-packs-as-complete-starter-sites_axvbh.md).

## What still needs a build

Without a rebuild:

- Provide a pack on moox.org
- Load a pack through `moox-plugins`, from moox.org or by manual upload
- Keep a loaded pack unused

On use or demo activation:

- Import media into Moox Media
- Run a demo seeder
- Rebuild the frontend

With a crate or package rebuild:

- Install a crate or package through `moox-plugins`
- New components or new behavior
- New loader routes or new template functions
- A new variable that no component reads yet

If the app cannot reach moox.org, a Super-Admin downloads the pack elsewhere and uploads it through `moox-plugins`. If `moox-plugins` is missing, installing is disabled, or the file system is read-only, the app uses only the packs that were shipped with it.

## Open

These questions stay on this contract until the concept review assigns or decides them:

- Whether layout packs and theme packs are one pack or two.
- Whether admin layouts use the same pack contract as website layouts.
- What exactly the frontend rebuild covers when a pack is used or a demo is activated.
- Media Library has no scope in [`work/scopes.md`](../../scopes.md) yet.
- Pack and Demo pack are not yet in the README nomenclature.
- Whether the earlier icon decision that every set is its own package now means a pack.

Moved to child issues:

- Pack format, manifest fields, versioning, storage path and public URL: [pcau7](components_define-the-pack-format_pcau7.md).
- How a preselection ships beside the binary: [wlhjb](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md).

## Done when

- The Hub, Plugins and pack contract for icons, fonts, themes, layouts and demo packs is recorded here, with decided, proposed and open parts separated.
- Loading a pack stays separate from using it or activating a demo.
- Packs can be installed from moox.org or by manual download and upload.
- `moox-plugins` is optional. Super-Admin config can enable or disable installing packs, packages or crates.
- Media import, seeding and frontend rebuild happen only on use or demo activation.
- The child issues and the related icon, font, theme and layout issues depend on this contract, with a start point after the format.
- The open questions that still block the pack format are decided here or moved to [pcau7](components_define-the-pack-format_pcau7.md).
