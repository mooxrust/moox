---
id: qil60
title: Define the API contract with data tables, authentication and OpenAPI
type: feature
status: done
priority: 2
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, moox/moox-user, repo/xtask, repo/npm, repo/docs]
parent: ucdz9
blocked_by: []
assignee: alf_grok_moox-api_contract-qil60
github:
---

# Define the API contract with data tables, authentication and OpenAPI

## Description

Step 1 of [Moox API V1](api_v1_ucdz9.md). Create `moox-api` and take one read-only resource through every layer, from the crate definition to a generated client. The following steps extend this path.

Today crates register their REST routes by hand, the `rest` key in `[package.metadata.moox]` is only a flag, and every frontend package writes its API types by hand. utoipa, Scalar and Orval are in the [tech stack](../../../README.md#tech-stack) but not wired.

## Contract

- A crate registers its admin definition with `moox-api`. The definition carries a format version.
- `moox-api` owns the route group of the admin API, with session, CSRF protection and authentication. Crates never register routes for it themselves. The `api` group of Laravel Rust, which `moox-test` uses today, has no session and is not suitable.
- A resource names its fields, table columns, sorting, filters, search, pagination, default order and empty state. It marks fields that are permanently locked.
- V1 defines the slots of the UI specification, and the [admin layouts](admin_shared-ui_karc4.md) use them. This step covers the list: title, description, actions, search, filters, views, columns, row actions and pagination. The following steps add the slots for forms, details and relations.
- The UI specification has a published schema. Its endpoint is part of the OpenAPI specification, so Orval generates the types of both from one source.
- There is one query language for filters, sorting, search and includes. Its format is that of the Spatie Query Builder: `filter[name]=…`, `sort=-created_at`, `include=tags`. Only what the definition allows is accepted. The format is fixed, the implementation is not: use `spatie-laravel-query-builder` from the [tech stack](../../../README.md#tech-stack). Version 0.1.3 declares support for Laravel Rust 0.5, which was read from its metadata and not tried. If it fails with tenancy or typed models, `moox-api` implements the same format itself.
- Every resource, action and other endpoint names its API (admin, website or block) and the permission it needs. A definition without them does not compile.
- Lists, single records, pagination, filters and errors have one documented format for all crates.
- `moox-api` builds the paths from API, version, area and resource, following the [binding routes](api_v1_ucdz9.md#routes). A crate names only its area and its resources.
- Endpoints that are not resources, such as streams, remain possible under the same rules.

### Stability

- Within a version, additions are allowed. Renaming and removing need a new version.
- New endpoints can be marked as preview until they are promised as stable.
- Every crate commits its generated OpenAPI specification next to its definition. CI checks that the file is current and compares it with the version on `main`, so breaking changes are reported and visible in the review.

## Protection

- The decision who may enter sits behind an interface that [permissions](permission_access-control_ycloa.md) can take over later.
- The server checks every request, every record and the tenant. Only fields named in the definition leave the server.
- Page size, sorting and filters are limited to what the definition allows. Requests are rate limited through the cache store of Laravel Rust. In production this must be the database or Redis, because the memory store counts per process.
- A field that is locked or hidden for a request is also excluded from filters, sorting and search. Otherwise its value can be inferred from the results.

### Who may enter

The maintainer decided the two roles, which are described in [access control](permission_access-control_ycloa.md#roles), and that no app runs without a login. The rules for tenants and for the time until then are derived from the existing tenancy and from the principle that everything is closed until it is opened.

- V1 admits the roles Super-Admin and Admin and rejects every other signed-in user.
- Today the users of `moox-tenancy` carry only a `super_admin` flag. This step adds the mark for Admin.
- With tenancy, an Admin belongs to one tenant and never reaches another. The Super-Admin keeps entering a tenant through the existing impersonation.
- During impersonation the session is signed in as the tenant user and also carries the id of the Super-Admin. The admin API decides by the Super-Admin, who has full admin rights in this tenant even if the tenant user is no Admin. It checks on every request that the account is still an active Super-Admin and that the impersonation has not expired.
- Creating tenant users stays closed to everyone until [permissions](permission_access-control_ycloa.md) exist. Tests create an Admin through the existing test helper of `moox-tenancy`, extended by the mark. For local use, `moox-test` gets a seeder with a tenant and an Admin that refuses to run outside the local environment.
- Every app gets a login, including Datio. Until [admin login](admin_login_hrug9.md) provides it there, such an app rejects every request to the admin API.

V1 can therefore be built and tested in `moox-test` without waiting for the issues on login, users and permissions.

## Open

Review findings, recorded so they are not only in chat:

- `spatie-laravel-query-builder` 0.1.3 depends on `laravel-rust >=0.3.0, <1.0`. Support for Laravel Rust 0.5 was inferred from that range and not tried. The fallback in the contract stays.
- The waiting list of the route test names Jobs, Datio and `/api/tenancy`. It does not yet name `/api/status` or `/api/version`. After `moox-test` moves in this step, `/api/status` needs a new path or a list entry.

## Done when

- `moox-test` serves posts and tags below `/api/admin/v1/test/` through its definition, without hand-written routes. Two crates that claim the same path stop the start with a clear message.
- An enabled crate exposes its resources without code in the blueprint beyond its provider.
- The OpenAPI specification and the UI specification are generated from the same definition, and the UI specification is valid against its schema. Scalar shows the API only to Admin and Super-Admin.
- At least one package uses a generated typed client, including the types of the UI specification.
- One test walks all API routes of an app. It fails when a route answers without a login and is not explicitly marked as open. Two lists hold the exceptions: endpoints that are open on purpose, such as the login and `/up`, and existing routes that wait for [API protection](user_api-protection_nvp9s.md), including those of Jobs, Datio and `/api/tenancy`. The second list may only become shorter.
- Tests prove that a hidden field cannot be filtered, sorted or searched, and that a breaking change of the specification is reported.
- Tests admit an Admin in the own tenant, and a Super-Admin who impersonates a user without admin rights. They reject an expired impersonation and a Super-Admin who was disabled in the meantime.
- Tests reject guests, signed-in users who are neither Admin nor Super-Admin, requests without CSRF protection, records of another tenant, and fields, filters or page sizes that are not allowed.
