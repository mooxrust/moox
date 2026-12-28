---
id: ftxjg
title: Support platform and tenant admin themes
type: feature
status: open
priority: 4
scope: [moox/moox-admin]
affects: [moox/moox-components, moox/moox-jobs, moox/moox-test, moox/moox-webshell, datio/datio-core, datio/datio-worker, datio/datio-webshell]
parent: karc4
blocked_by: [y9huf, karc4, syytf]
assignee:
github:
---

# Support platform and tenant admin themes

## Description

Store platform defaults and tenant overrides in the database. Resolve the open questions below before implementation.

The default CSS variables come from a shipped theme pack, used first in [syytf](theme_use-shipped-theme-packs-for-admin-and-website_syytf.md) under the pack contract in [yh0iy](components_load-icons-fonts-themes-and-layouts-without-compiling_yh0iy.md). This issue keeps the database layer on top of that pack.

## Done when

- Admin packages share the platform theme when tenancy is disabled.
- A tenant inherits platform defaults and can override or reset individual settings without affecting other tenants.
- Verify changes without rebuilding assets and test tenant isolation, cache invalidation and fallback behavior.

## Design proposal

Original proposal owner: `adrolli`.

Every tenant can have its own admin theme. It holds only the differences from the platform theme. As long as there is no tenancy, the platform theme applies everywhere.

The later transition needs no rebuild if three things are fixed from the start: every stored theme carries a scope of validity, exactly one place determines the current tenant, and packages know nothing about tenants.

Storage, inheritance and delivery of themes live in `moox-admin`, together with the [admin shell and layouts](admin_shared-ui_karc4.md). The variables are defined by the [shared UI foundation](components_ui-foundation_y9huf.md). The components that use them are implemented in the `moox-admin` package and delivered by `moox-admin`.

This design is a draft. Implementation is not approved. What is decided and what is only proposed is listed under [Decisions](#decisions).

## Which theme applies

Four levels are stacked. Each one overrides only the values it sets itself.

| Level | Changed by | Available |
| --- | --- | --- |
| 1. Default, built into the crate | Moox, with a release | From the first version |
| 2. Platform | Platform admin | From the first version |
| 3. Tenant | Tenant admin | With tenancy |
| 4. Light or dark | Each person | From the first version |

When the platform changes its font, every tenant without its own font gets the new one. When a tenant resets its theme, the platform theme applies again.

Pages without a tenant show the platform theme. This covers the management of all tenants and unknown domains.

## Transition to tenancy

| | Today | With tenancy |
| --- | --- | --- |
| Scope of validity in the database | only `platform` | also `tenant:<key>` |
| Current tenant | always none | provided by tenancy |
| Existing theme | applies to everyone | stays unchanged and becomes the base |
| Packages such as Jobs | include the theme | no change |

These rules apply from the first version:

1. **One place determines the tenant.** `moox-admin` asks a small interface for the current tenant. Without tenancy it answers "none". Later, tenancy supplies the value, whichever tenancy crate is used.
2. **The tenant never comes from a UI request.** The server determines it. Otherwise one tenant could change the theme of another.
3. **The key is immutable.** It is neither name nor domain, because both can change.
4. **Themes are stored centrally in the platform database.** This also holds if tenants get their own databases later. Queries name this connection explicitly.
5. **Every cache is separated by scope of validity,** on the server and in the browser.
6. **When in doubt, the platform theme applies.** An error must never show the theme of another tenant and never prevent a page from loading.

## How a change takes effect immediately

1. The crate `moox-admin` stores every change as a new version. Earlier versions can be restored.
2. It serves the merged theme as CSS. The address contains a checksum of the content, and the browser asks whether it is still current before using it.
3. Every admin page loads the CSS of the shared UI first, then the CSS of the package, and this theme last.
4. Open, visible pages ask for the checksum every 2 seconds and replace only the stylesheet when it changed.

For step 4, short polling is more robust than SSE. Over HTTP/1.1, browsers allow only about six concurrent connections per server, and Jobs already uses one per tab for its live stream.

The CSS classes of the shared UI get their own prefix, so package CSS cannot override them. Tailwind then also renames the variable `--spacing`. It must be connected explicitly, otherwise spacing from the theme has no effect.

### Integration into other crates

Every crate with an admin UI brings `moox-admin` as a dependency. No additional entry in `app.rs` is needed. Every package stays an application of its own and runs alone. The admin shell comes with this crate, so no separate shell application is needed.

### What can change without a new build

| Area | Immediately | Needs a build |
| --- | --- | --- |
| Appearance | Colors, font, radii, spacing, shadows | New variables that no component uses yet |
| Brand | Logo and name, when pages read them from the crate | New places for the logo |
| Layout | Provided variants such as density or menu on top or at the side, always for the whole platform | New layouts |
| Components | Appearance through the variables | New components and changed behavior |

A build means the build of the app. Individual packages need no rebuild for new components or layouts, because the browser loads the shared UI from `moox-admin`.

## What we can take from tweakcn

[tweakcn](https://github.com/jnsahaj/tweakcn) is licensed under Apache 2.0. Its code may be used and changed, also commercially. We must include the license text, keep copyright notices and mark changed files. Name and brand may not be used. This is our reading of the license, not legal advice.

| Part of tweakcn | Proposal | Reason |
| --- | --- | --- |
| Theme format with variable names | Adopt | These are the shadcn names our shells already use |
| 42 finished themes | Adopt | Plain data |
| Color conversion, shadows, contrast check, CSS import | Adapt | Mostly self-contained functions |
| Sliders, color picker, preview | Use as a reference | Tied to Next.js, Radix and Zustand; Moox uses Base UI and TanStack |
| AI chat, accounts, payment, community | Leave out | Tied to external services |

Embedding the complete application is not worthwhile. It is a separate Next.js application with a Node server and its own database.

With the CSS import, themes can also be designed on tweakcn.com and pasted into Moox. tweakcn loads fonts from Google. Moox should serve them itself, so no visitor data goes to Google.

## Changes to existing packages

- **`moox-webshell` and `datio-webshell`:** They are to be removed, `moox-admin` takes over. Until then they lack the theme CSS in the page and single variables such as `--input`. Some reds are hard-coded in `datio-worker`.
- **`moox-jobs`:** `--muted` is a text color there and a background color in the shared format. Without a change, text would be barely readable.
- **Status colors:** tweakcn has no variables for success and warning. Moox adds `--success` and `--warning`.

## Evidence

The tests ran in small experiments outside the repository, not in a Laravel Rust application.

| Statement | State | Basis |
| --- | --- | --- |
| A new theme takes effect in several packages without a build or reload | Tested | Current builds of three UIs with a test server |
| Tenant themes are added without changing the table or existing data | Tested | PostgreSQL 16, shared database |
| PostgreSQL prevents reading and overwriting themes of others | Tested | Row-level security with a separate database role |
| A plain version number in the address shows tenant B the theme of A, the checksum does not | Tested | Chromium, same domain, switching between three tenants |
| A prefix keeps package CSS from overriding the shared UI | Tested | Two simplified packages in Chromium |
| A crate can bring `moox-admin`, duplicate entries are merged | Verified in source | laravel-rust 0.5.0 |
| A query can name its database connection explicitly | Verified in source | laravel-rust 0.5.0 |
| Laravel Rust passes values such as the tenant on to jobs | Verified in source | laravel-rust 0.5.0 |
| Moox considers tenant separation through permissions and row-level security | Only indicated | See the [tenancy issue](tenancy_architecture_hg426.md) for the current scope |
| Tenants are customers or organizations within a platform | Assumed | To be decided |
| Separate databases per tenant work with this design | Assumed | Derived from source, not tested |

## Risks

| Risk | Consequence | Precaution |
| --- | --- | --- |
| There is no authentication yet | Anyone could change themes | Writing stays locked until authentication and permissions exist, except in local environments |
| All blueprints connect as database user `postgres` | Row-level security has no effect for this user | Introduce a database role without special privileges before tenancy |
| Tenancy crates for Laravel Rust are very young | An early commitment would be expensive | An interface instead of a fixed dependency |
| Foreign CSS in theme values | Pages could be manipulated | Accept only known variables with validated values |
| Poorly readable colors | The UI becomes unusable | Contrast check before publishing and a fixed address for resetting |
| Deleted tenant | Themes remain | Deleting the tenant also removes its themes |

Of seven tenancy crates checked, only [rupirate-tenancy](https://crates.io/crates/rupirate-tenancy) names version 0.5, which Moox uses, as supported. It had 41 downloads on 2026-12-24. The others require older versions.

## Decisions

### Decided

- Changes to the admin UI are possible globally and take effect immediately.
- A dedicated crate provides this. Every crate with an admin UI includes it.
- Themes per tenant are preferred over themes per platform. Tenancy is not implemented yet.
- Every package runs on its own, without an additional shell application.

### Proposed

The technical design in this document, including the use of tweakcn.

### Open

1. **What is a tenant?** Proposal: a customer or organization within a platform, with any number of domains. The key depends on this.
2. **What may a tenant change?** Proposal: colors, font, radii and logo. Layout and status colors stay with the platform.
3. **Does Jobs belong to the platform or the tenant?** Jobs manages all queues of the platform today. Proposal: it always shows the platform theme.
4. **How are tenants separated?** One shared database or one per tenant. This proposal supports both. The decision belongs in the [tenancy issue](tenancy_architecture_hg426.md).
5. **Does tenancy come before themes?** Proposal: no. The definition of a tenant is enough at first, the implementation can follow later.
6. **Which finished themes do we ship?** All 42 from tweakcn or a small selection.
7. **Does a theme also apply to the website?** The shared variables allow it.

## Sources

- [tweakcn](https://github.com/jnsahaj/tweakcn): source and license
- [laravel-rust 0.5.0](https://crates.io/crates/laravel-rust): source of providers, context and database connections
- This repository at commit `eaf7ef7`
- Tenancy crates checked: [laravel-rust-tenancy](https://crates.io/crates/laravel-rust-tenancy), [tenantry-laravel](https://crates.io/crates/tenantry-laravel), [laravel-tenancy-kit](https://crates.io/crates/laravel-tenancy-kit), [laravel-tenants](https://crates.io/crates/laravel-tenants), [laravel-tenanted](https://crates.io/crates/laravel-tenanted), [laravel-multitenancy](https://crates.io/crates/laravel-multitenancy), [rupirate-tenancy](https://crates.io/crates/rupirate-tenancy)
- [spatie-laravel-permission](https://crates.io/crates/spatie-laravel-permission): supports permissions per team according to its README
