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
- A resource names its fields, table columns, sorting, filters, search, pagination, default order and empty state. It marks fields that are permanently locked.
- The UI specification fits the slots of the page templates proposed in the [shared admin UI](admin_shared-ui_karc4.md).
- Every resource, action and other endpoint names its area and the permission it needs. A definition without them does not compile.
- Lists, single records, pagination, filters and errors have one documented format for all crates.
- `moox-api` builds the paths from area, version and crate, following the [binding routes](api_v1_ucdz9.md#routes). A crate names only its own part.
- Endpoints that are not resources, such as streams, remain possible under the same rules.

### Stability

- Within a version, additions are allowed. Renaming and removing need a new version.
- New endpoints can be marked as preview until they are promised as stable.
- CI compares the OpenAPI specification with the previous state and reports breaking changes.

## Protection

- Routes in the `api` group of Laravel Rust have no session. The admin API needs session authentication and CSRF protection.
- V1 admits administrators only. The decision sits behind an interface that [permissions](permission_access-control_ycloa.md) can take over later.
- The server checks every request, every record and the tenant. Only fields named in the definition leave the server.
- Page size, sorting and filters are limited to what the definition allows. Requests are rate limited.
- A field that is locked or hidden for a request is also excluded from filters, sorting and search. Otherwise its value can be inferred from the results.

## Open

- How an administrator is recognised in apps without `moox-tenancy`. The only login today is in that crate, and [admin login](admin_login_hrug9.md) covers the sign-in page.

## Done when

- `moox-test` serves posts and tags below `/api/admin/v1/` through its definition, without hand-written routes. Two crates that claim the same path stop the start with a clear message.
- An enabled crate exposes its resources without code in the blueprint beyond its provider.
- The OpenAPI specification and the UI specification are generated from the same definition. Scalar shows the API to administrators only.
- At least one package uses a generated typed client.
- One test walks all API routes of an app. It fails when a route answers without a login and is not explicitly marked as open. The existing routes of Jobs and Datio are listed as temporary exceptions until [API protection](user_api-protection_nvp9s.md) is done.
- Tests prove that a hidden field cannot be filtered, sorted or searched, and that a breaking change of the specification is reported.
- Tests reject guests, signed-in users who are not administrators, requests without CSRF protection, records of another tenant, and fields, filters or page sizes that are not allowed.
