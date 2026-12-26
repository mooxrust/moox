---
id: qil60
title: Define the API contract with data tables, authentication and OpenAPI
type: feature
status: open
priority: 2
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, moox/moox-user, repo/xtask, repo/npm, repo/docs]
parent: ucdz9
blocked_by: []
assignee:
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
- There is one query language for filters, sorting, search and includes. It follows the Spatie Query Builder from the [tech stack](../../../README.md#tech-stack), and only what the definition allows is accepted. Check in this step whether the crate fits the current Laravel Rust version.
- Every resource, action and other endpoint names its area and the permission it needs. A definition without them does not compile.
- Lists, single records, pagination, filters and errors have one documented format for all crates.
- `moox-api` builds the paths from area, version and crate, following the [binding routes](api_v1_ucdz9.md#routes). A crate names only its own part.
- Endpoints that are not resources, such as streams, remain possible under the same rules.

### Stability

- Within a version, additions are allowed. Renaming and removing need a new version.
- New endpoints can be marked as preview until they are promised as stable.
- CI compares the OpenAPI specification with the previous state and reports breaking changes.

## Protection

- The decision who may enter sits behind an interface that [permissions](permission_access-control_ycloa.md) can take over later.
- The server checks every request, every record and the tenant. Only fields named in the definition leave the server.
- Page size, sorting and filters are limited to what the definition allows. Requests are rate limited through the cache store of Laravel Rust. In production this must be the database or Redis, because the memory store counts per process.
- A field that is locked or hidden for a request is also excluded from filters, sorting and search. Otherwise its value can be inferred from the results.

### Who may enter

The maintainer decided the two roles, which are described in [access control](permission_access-control_ycloa.md#roles). The rules for tenants and for apps without a login are derived from the existing tenancy and from the principle that everything is closed until it is opened.

- V1 admits the roles Super-Admin and Admin and rejects every other signed-in user.
- Today the users of `moox-tenancy` carry only a `super_admin` flag. This step adds the mark for Admin.
- With tenancy, an Admin belongs to one tenant and never reaches another. The Super-Admin keeps entering a tenant through the existing impersonation and has full admin rights there.
- An app without an identity source, such as Datio today, rejects every request to the admin API. It opens once [admin login](admin_login_hrug9.md) and [users](user_management_x0jb5.md) provide one.

V1 can therefore be built and tested in `moox-test` without waiting for the issues on login, users and permissions.

## Done when

- `moox-test` serves posts and tags below `/api/admin/v1/` through its definition, without hand-written routes. Two crates that claim the same path stop the start with a clear message.
- An enabled crate exposes its resources without code in the blueprint beyond its provider.
- The OpenAPI specification and the UI specification are generated from the same definition, and the UI specification is valid against its schema. Scalar shows the API only to Admin and Super-Admin.
- At least one package uses a generated typed client, including the types of the UI specification.
- One test walks all API routes of an app. It fails when a route answers without a login and is not explicitly marked as open. The existing routes of Jobs and Datio are listed as temporary exceptions until [API protection](user_api-protection_nvp9s.md) is done.
- Tests prove that a hidden field cannot be filtered, sorted or searched, and that a breaking change of the specification is reported.
- Tests admit an Admin in the own tenant and a Super-Admin through impersonation.
- Tests reject guests, signed-in users who are neither Admin nor Super-Admin, requests without CSRF protection, records of another tenant, and fields, filters or page sizes that are not allowed.
