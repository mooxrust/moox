---
id: ucdz9
title: Deliver Moox API V1 with the admin definition
type: feature
status: open
priority: 2
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, moox/moox-user, repo/xtask, repo/npm, repo/docs]
parent:
blocked_by: [qil60, iyosq, g8bmf, hl88f]
assignee:
github:
---

# Deliver Moox API V1 with the admin definition

## Description

Moox API V1 establishes the contract between the crates and one central API crate, `moox-api`. Crates describe what they offer. The central crate serves, protects and documents it. This is iteration 1 of 4.

A crate can carry several definitions. V1 implements the first one, the **admin definition**, for the Moox admin and internal use. It is modelled on the concepts of Filament and holds everything the admin needs to know about a resource: presentation, validation, forms, data tables, relations, relation managers, actions and reactive components.

This issue replaces the earlier issues on OpenAPI generation and on REST route registration. Their results are part of V1.

| Step | Issue |
| --- | --- |
| 1 | [Contract, data tables, authentication and OpenAPI](api_contract_qil60.md) |
| 2 | [Forms, validation and writing](api_forms_iyosq.md) |
| 3 | [Relations and relation managers](api_relations_g8bmf.md) |
| 4 | [Actions, reactive components and TOML overrides](api_actions_hl88f.md) |

## Decided by the maintainer

- One crate, `moox-api`, serves all areas: admin, website and block. Dependencies point only from packages to `moox-api`.
- Admin and website share the technical foundation. Their definitions, resources and rules stay strictly separate.
- One definition in Rust produces two documents: the **OpenAPI specification** for endpoints and data, and our own **UI specification** for columns, form layout, relation managers and actions. OpenAPI cannot express the second.
- Three layers in a fixed order: crate, then TOML, then the settings made in the UI. A layer cannot re-enable what an earlier layer forbids.
- Everything is closed until it is opened. Checks per record, tenant isolation, field allowlists and limits belong in V1.
- An action never lives in its route, so another protocol can use it later.

### Routes

`/admin` and `/api` are binding namespaces. No website page or crate may claim them for anything else.

| Route | Purpose | Example | State |
| --- | --- | --- | --- |
| `/admin/<area>` | Admin UI | `/admin/jobs`, `/admin/users` | Decided |
| `/api/admin/v1/<area>` | Admin API | `/api/admin/v1/jobs` | Decided |
| `/api/web/v1/<area>` | Website API | `/api/web/v1/commerce` | Decided |
| `/api/blocks` | Block API | | Structure and version open, see the [block definition](api_blocks_fb02j.md) |
| `/api/custom` | Custom APIs created in the configurator | | Structure and version open, see the [external clients](api_clients_f2v0i.md) |

## Later iterations

| Iteration | Issue |
| --- | --- |
| 2 | [Website definition and headless mode](api_website_eswoq.md) |
| 3 | [API configurator and external clients](api_clients_f2v0i.md) |
| 4 | [Block definition and continued hardening](api_blocks_fb02j.md) |

Work that is unclear and not needed for V1 moves to these issues.

## Not part of V1

- An admin UI that renders the definition. It belongs to the [shared admin UI](admin_shared-ui_karc4.md).
- Tokens and access for external clients.
- Moving the existing routes of Jobs and Datio behind the contract. They stay open until [API protection](user_api-protection_nvp9s.md) is done, so apps must still not be exposed.

## Done when

- All four steps are done, with posts and tags in `moox-test` as the working reference.
- One shared contract test can be run against every crate that carries an admin definition.
- The READMEs of `moox-api` and `moox-test` describe the contract for crate authors.
