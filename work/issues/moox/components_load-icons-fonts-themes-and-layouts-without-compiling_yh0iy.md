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
- A Demo pack will later require a font, an icon set, a theme and a layout, and it brings assets and content. Demo packs can create complete websites, similar to WordPress themes.
- Loading a pack does not import media or content and does not change the website. Those steps happen only when a pack is used or a demo is activated.
- Using a pack never needs a frontend build. Moox Web generates the website pages in Rust. After a switch it renders the pages again and renews the cache. An installed app needs no Node, pnpm or Vite.
- A layout pack brings its finished CSS.
- A layout pack is a complete website template. The name stays Layout.
- Layout packs are for the website and are used when Moox Web generates the pages. Admin layouts are not packs for now. They ship with `moox-admin`.
- Layouts are checked so that no harmful code can be imported.
- The pack contract covers trust: a signature from the Hub, a rule for unsigned uploads, protection against paths outside the pack, size limits when unpacking, and sanitizing of SVG and CSS.
- Demo content is JSON, not SQL and not compiled Rust. An importer in `moox-plugins` checks for data that would be overwritten before it writes.
- Moox Packer generates packs of every kind. It is a development crate and is not installed in production. See [Moox Packer](../inbox/generate-packs-with-moox-packer_e5kg4.md) and [development crates](../inbox/keep-development-crates-out-of-production_a6asq.md).
- Packs do not need npm. npm stays the frontend build of the Vite packages.
- The existing decisions on [icons](icons_provide-switchable-icon-sets-as-separate-packages_qf8l7.md), [fonts](fonts_provide-self-hosted-fonts-with-access-to-the-full-catalog_uw800.md), [admin themes](admin_themes_ftxjg.md) and [website pages](theme_website-pages_k4k1j.md) stay in force.

## Three steps

| Step | Crate | Result | Rebuild |
| --- | --- | --- | --- |
| Provide | `moox-hub` | Packs are published on moox.org | No |
| Load | `moox-plugins` | Packs are fetched from moox.org, or uploaded by hand, then stored in the app and listed as available | No |
| Use or activate | Catalog crates, Admin, Web, Mail, Media | Pack is applied. Pages are rendered again and the cache is renewed. Demo activation also imports media and content | No |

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
      gz1si  use shipped layout packs              blocked_by wlhjb, mew9a
      pezsz  Hub lists packs on moox.org           blocked_by wlhjb
    e5kg4  Moox Packer generates packs            blocked_by pcau7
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
4. After the first packs: the use issues for icons, fonts and themes, and [pezsz](hub_provide-packs-on-moox-org-with-moox-hub_pezsz.md). Layouts also wait for [website routing](web_route-website-requests-through-moox-web_mew9a.md).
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
| Layout pack | Complete website template: page types, header, footer, navigation, partials, finished CSS and images |
| Demo pack | Required font, icon set, theme and layout, plus assets and content as JSON |

A small preselection can ship as packs beside the binary. The full catalog ships as metadata and stays searchable.

Catalog crates keep their own rules. `moox-plugins` loads, verifies and stores packs.

A small crate, for example `moox-packs`, reads and validates packs, knows which packs are available and which are active. `moox-plugins` builds on it and stays optional. Without such a crate, an app without Plugins has no owner for reading its shipped packs. The alternative is to require `moox-plugins` everywhere and only switch off installing. Then every crate with an admin UI would bring the whole package manager. The crate would need a new scope.

Packs live on a storage disk, local or S3-compatible, as media does. The active selection lives in the database, so several servers show the same state. Laravel Rust reads templates only from a local directory or from the binary, so each server needs a local copy of layouts. Icons, fonts and CSS are not affected.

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

A layout pack is a complete website template. `moox-web` uses the active layout when it generates the pages. Colors, fonts, radii, spacing and shadows stay in the theme pack.

Moox defines the page types a layout provides and the data each one receives, so layouts can be switched. A missing page type falls back to the default layout.

The finished CSS is needed because Tailwind only writes the classes it finds in the templates at build time. The compiled CSS of `moox-web` does not contain classes that only a later layout uses.

Outside debug mode, Laravel Rust caches views by name until restart. Immutable paths per pack version should avoid the restart. This follows from its source and is not tested.

The check of a layout has three stages:

1. On import, only allowed file types, functions and variables pass. Everything unknown is rejected.
2. When rendering, the layout runs in a restricted template environment. The normal environment offers functions such as `session()` and `csrf_token()`, which a foreign layout must not reach.
3. In the browser, inline JavaScript and foreign servers are blocked by a Content Security Policy. JavaScript files are allowed only in signed packs.

Shipped website layout packs are used in [gz1si](web_use-shipped-layout-packs-for-website-pages_gz1si.md). Admin layouts ship with `moox-admin`.

### Demo packs

A Demo pack is the complete starter, not a fifth name for a theme. Loading it only makes it available. Activating it:

1. Checks that the required font, icon set, theme and layout packs are present
2. Imports its assets into Moox Media
3. Imports its JSON content after a check for data that would be overwritten
4. Renders the pages again and renews the cache

User uploads stay in Moox Media. Icons and fonts are not Media Library items.

Demo activation is [axvbh](demo_activate-demo-packs-as-complete-starter-sites_axvbh.md).

### Media packs

Media assets could be a pack kind of their own, `media`, that demo packs refer to. Then assets can also be loaded without a demo. Until this is decided, assets are part of a demo pack.

### Later: packages and crates

Packs, packages and crates share only id, version, dependencies, compatibility, license, signature and the Hub index. Installing stays separate. A crate needs source, toolchain, build and rollback, which an installed app does not have. This depends on [packaging](../repo/xtask_packaging_hhj9g.md) and [app composition](../repo/xtask_app-composition_goio0.md). For now the manifest only needs an extensible `kind`.

## What still needs a build

Without a rebuild:

- Provide a pack on moox.org
- Load a pack through `moox-plugins`, from moox.org or by manual upload
- Keep a loaded pack unused
- Use a pack: render the pages again and renew the cache
- Activate a demo: also import media into Moox Media and the JSON content

With a crate or package rebuild:

- Install a crate or package through `moox-plugins`
- New components or new behavior
- New loader routes or new template functions
- A new variable that no component reads yet

If the app cannot reach moox.org, a Super-Admin downloads the pack elsewhere and uploads it through `moox-plugins`. If `moox-plugins` is missing, installing is disabled, or the file system is read-only, the app uses only the packs that were shipped with it.

## Open

These questions stay on this contract until the concept review assigns or decides them:

- Whether a separate crate such as `moox-packs` reads packs, or `moox-plugins` becomes mandatory.
- Whether media assets are a pack kind of their own.
- How Hub, Package Registry, Builder, Designer and Packer divide the work on packs, packages and crates.
- Media Library has no scope in [`work/scopes.md`](../../scopes.md) yet.
- Pack, Layout and Demo pack are not yet in the README nomenclature. The entry for Theme is corrected.
- Whether the earlier icon decision that every set is its own package now means a pack. Proposal: yes.

Moved to child issues:

- Pack format, manifest fields, versioning, storage path and public URL: [pcau7](components_define-the-pack-format_pcau7.md).
- How a preselection ships beside the binary: [wlhjb](components_create-the-first-icon-font-theme-and-layout-packs_wlhjb.md).

## Done when

- The Hub, Plugins and pack contract for icons, fonts, themes, layouts and demo packs is recorded here, with decided, proposed and open parts separated.
- Loading a pack stays separate from using it or activating a demo.
- Packs can be installed from moox.org or by manual download and upload.
- `moox-plugins` is optional. Super-Admin config can enable or disable installing packs, packages or crates.
- Media and content import happen only on demo activation. Using a pack renders the pages again and needs no frontend build.
- The child issues and the related icon, font, theme and layout issues depend on this contract, with a start point after the format.
- The open questions that still block the pack format are decided here or moved to [pcau7](components_define-the-pack-format_pcau7.md).
