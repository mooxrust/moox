# Scopes

Attention: This is subject to change. As with Issue iwdoa - [Rename scopes to parts and list them by app](https://github.com/mooxrust/moox/blob/main/work/issues/repo/xtask_rename-scopes-to-parts_iwdoa.md), the new term will be `part`.

This is the fixed list of scopes. Issues use only names from this list, plus the wildcards below. A missing scope is added here first, in a change that a human approves. How scopes are used is defined in [`README.md`](README.md#scope).

The second part of a scope is the directory name of the crate, package or blueprint. Groups only order this list. They are not part of the name, because a component such as Moox Jobs is used by many apps.

| State | Meaning |
| --- | --- |
| exists | Has tracked files |
| planned | Named and reserved, no files yet |
| unclear | Named, need not confirmed |

Wildcards: `moox/*`, `datio/*` and `repo/*` cover a whole product, `datio/datio-source-*` covers all Datio sources.

## Monorepo

| Scope | Covers | State |
| --- | --- | --- |
| `repo/rust` | Rust workspace: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` | exists |
| `repo/npm` | npm workspace: `package.json`, `pnpm-workspace.yaml`, `vite.config.ts` | exists |
| `repo/xtask` | `xtask/`, `justfile`, `.gitignore`, `.agents/setup`, `.agents/resume`, `.github/workflows/` | exists |
| `repo/docs` | `LICENSE`, `README.md`, `AGENTS.md`, `CLAUDE.md`, `.github/pull_request_template.md`, `design/` and the index READMEs in `apps/`, `blueprints/`, `crates/` and `packages/` | exists |

## Moox

### Moox App

| Scope | Name | Purpose | State |
| --- | --- | --- | --- |
| `moox/moox` | Moox App | The app that composes the components below | exists |
| `moox/moox-tenancy` | Moox Tenancy | Tenancy for Laravel Rust | exists |
| `moox/moox-core` | Moox Core | Installer | exists |
| `moox/moox-jobs` | Moox Jobs | Queues, workers, jobs, status and control | exists |
| `moox/moox-schedule` | Moox Schedule | Scheduled tasks | exists |
| `moox/moox-api` | Moox API | Contract between crates and the central API: admin, website and block | exists |
| `moox/moox-api` | Moox API | Contract between crates and the central API: admin, website and block | planned |
| `moox/moox-components` | Moox Components | Defines admin and web components, shared variables and an optional alignment contract | exists |
| `moox/moox-fonts` | Moox Fonts | Self-hosted fonts, selectable without a font API | planned |
| `moox/moox-icons` | Moox Icons | Switchable icon sets, each set its own package | planned |
| `moox/moox-admin` | Moox Admin | Admin UI delivery, shell, navigation, layouts, admin themes | exists |
| `moox/moox-ai` | Moox AI | Shared AI features and integrations for Moox applications | planned |
| `moox/moox-connect` | Moox Connect | Fetch data from external APIs | planned |
| `moox/moox-transform` | Moox Transform | Map source records to target schemas | planned |
| `moox/moox-user` | Moox User | Users | planned |
| `moox/moox-permission` | Moox Permission | Permissions, based on Spatie Permission | planned |
| `moox/moox-taxonomies` | Moox Taxonomies | Taxonomies | planned |
| `moox/moox-pages` | Moox Pages | CMS | planned |
| `moox/moox-blocks` | Moox Blocks | Gutenberg | planned |
| `moox/moox-web` | Moox Web | Connects themes, the website API and routing, including multisite, multi-domain and localization; delivers the web UI | exists |
| `moox/moox-theme` | Moox Theme | Design, layouts and partials of a website theme | planned |
| `moox/moox-cookie` | Moox Cookie | Cookies | planned |
| `moox/moox-commerce` | Moox Commerce | Shop, cart | planned |
| `moox/moox-products` | Moox Products | PIM | planned |
| `moox/moox-plugins` | Moox Plugins | Package manager | planned |
| `moox/moox-order` | Moox Order | Orders | planned |
| `moox/moox-delivery` | Moox Delivery | Delivery | planned |
| `moox/moox-invoice` | Moox Invoice | Invoices | planned |
| `moox/moox-billing` | Moox Billing | E-billing, as a package or SaaS | planned |

### Moox platforms and services

| Scope | Name | Purpose | State |
| --- | --- | --- | --- |
| `moox/moox-website` | Moox Website | Website of Moox | planned |
| `moox/moox-demo` | Moox Demo | Demo | planned |
| `moox/moox-hub` | Moox Hub | Plugins and themes | planned |
| `moox/moox-registry` | Moox Package Registry | Package registry, part of Moox Hub | planned |
| `moox/moox-central` | Moox Central | Run many Moox apps, for resellers, agencies and companies | exists |
| `moox/moox-devops` | Moox Devops | Monitor and deploy many Moox apps | exists |
| `moox/moox-build` | Moox Build | Generate Moox apps | exists |
| `moox/moox-builder` | Moox Builder | Develop and distribute plugins, part of Moox Build | planned |
| `moox/moox-designer` | Moox Designer | Develop and distribute themes, part of Moox Build | planned |
| `moox/moox-cloud` | Moox Cloud | Managed Moox on Laravel Cloud | exists |

### Development

| Scope | Name | Purpose | State |
| --- | --- | --- | --- |
| `moox/moox-test` | Moox Test | Fullstack reference | exists |
| `moox/moox-webshell` | Moox Webshell | Current admin host, to be replaced by Moox Admin according to a [shared admin UI proposal](issues/moox/admin_shared-ui_karc4.md) | exists |

## Datio

| Scope | Name | Purpose | State |
| --- | --- | --- | --- |
| `datio/datio-worker` | Datio Worker | Runs the sources, worker dashboard | exists |
| `datio/datio-source-crates-io` | Source crates.io | Schema and jobs, part of Datio Worker | exists |
| `datio/datio-source-go` | Source Go | Schema and jobs, part of Datio Worker | exists |
| `datio/datio-source-npm` | Source npm | Schema and jobs, part of Datio Worker | exists |
| `datio/datio-source-packagist` | Source Packagist | Schema and jobs, part of Datio Worker | exists |
| `datio/datio-source-repositories` | Source Repositories | Orders for repositories to fetch | exists |
| `datio/datio-source-github` | Source GitHub | GitHub repositories for packages, apps and other tools | exists |
| `datio/datio-sync` | Datio Sync | Derives source modes from data | exists |
| `datio/datio-webshell` | Datio Webshell | Current worker host, to be replaced by Moox Admin according to a [shared admin UI proposal](issues/moox/admin_shared-ui_karc4.md) | exists |
| `datio/datio-central` | Datio Central | Central platform | exists |
| `datio/datio-core` | Datio Core | Identity, source catalog and status, used by every Datio app | exists |
| `datio/datio-api` | Datio Rest | REST API | exists |
| `datio/datio-web` | Datio Web | App at `datio.test` | exists |
| `datio/datio-one` | Datio One | Purpose not described yet | planned |
| `datio/datio-hub` | Datio Hub | Purpose not described yet | planned |

## Others

| Scope | Name | Purpose | State |
| --- | --- | --- | --- |
| `laraverse/laraverse` | Laraverse | Laravel package search | exists |
| `alf/alf-mx` | Alf | Personal platform | exists |

## Tenancy

`shared` is one database with `tenant_id` and PostgreSQL RLS. `database` is one database per tenant. `later` starts without tenancy and tests later installation in both modes. `none` needs no tenancy and no tenancy test.

| Scope | Tenancy |
| --- | --- |
| `moox/moox-central` | `database` |
| `moox/moox-cloud` | `database` |
| `moox/moox-build` | `shared` |
| `moox/moox-test` | `shared` |
| `moox/moox` | `later`, test `shared` and `database` |
| `moox/moox-devops` | `later`, test `shared` and `database` |
| `moox/moox-website` | `none` |
| `moox/moox-demo` | `none` |
| `moox/moox-hub` | `none` |
| `moox/moox-registry` | `none` |
| `moox/moox-builder` | `none` |
| `moox/moox-designer` | `none` |
| `datio/datio-worker` | `none` |
| `datio/datio-source-crates-io` | `none` |
| `datio/datio-source-go` | `none` |
| `datio/datio-source-npm` | `none` |
| `datio/datio-source-packagist` | `none` |
| `datio/datio-source-repositories` | `none` |
| `datio/datio-source-github` | `none` |
| `datio/datio-sync` | `none` |
| `datio/datio-webshell` | `none` |
| `datio/datio-central` | `none` |
| `datio/datio-core` | `none` |
| `datio/datio-api` | `none` |
| `datio/datio-web` | `none` |
| `datio/datio-one` | `none` |
| `datio/datio-hub` | `none` |
| `laraverse/laraverse` | `none` |
| `alf/alf-mx` | `none` |
| `moox/moox-components` | `none` |
| `moox/moox-tenancy` | provides tenancy |
| `moox/moox-core` | tenancy-capable |
| `moox/moox-api` | tenancy-capable |
| `moox/moox-jobs` | tenancy-capable |
| `moox/moox-schedule` | tenancy-capable |
| `moox/moox-test` | tenancy-capable |
| `moox/moox-admin` | `none` |
| `moox/moox-web` | `none` |
| `moox/moox-webshell` | `none` |
