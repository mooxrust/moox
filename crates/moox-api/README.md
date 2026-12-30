# Moox API

`moox-api` is the contract between crates and the central API. A crate registers an admin definition. This crate owns the admin route group, authentication, OpenAPI and the UI specification.

Register `moox_api::ApiProvider` in the application `app.rs`. Crates call `moox_api::register` with the application registrar from their provider and do not register admin routes themselves. Each application keeps its own registry.

## Routes

`moox-api` builds paths from API, version, area and resource:

- Admin: `/api/admin/v1/<area>/<resource>`
- A resource with the name of its area is not repeated: `/api/admin/v1/users/{id}`

The admin API runs in the Laravel `web` group, so it has a session and CSRF protection. The Laravel `api` group has no session and is not used. Admin requests are answered as JSON, including validation errors.

Built-in endpoints, all closed to guests:

- `GET /api/admin/v1/openapi.json`
- `GET /api/admin/v1/ui`
- `GET /api/admin/v1/ui-schema`
- `GET /api/admin/v1/docs` — Scalar, only for Admin and Super-Admin
- `GET /api/admin/v1/docs/scalar.js` — pinned Scalar standalone script for that page

## Definition

A definition carries format version `1`. Each resource and endpoint names its API (`admin`, `website` or `block`) and the permission it needs. `Resource::new` and `Permission::new` require those values, so a definition without them does not compile.

A resource names fields, table columns, sorting, filters, search, includes, pagination, default order and empty state. A field may be marked nullable. Hidden fields stay out of filters, sorting and search. A locked field that remains visible may be used for sorting, filters and search when the definition allows it. Reading and writing are separate: a field is writable only when the definition marks it so. Hidden and locked fields cannot be writable. A resource or endpoint may be marked as preview until it is promised as stable. OpenAPI then sets `x-moox-preview` to `true`.

A writable resource also carries a form. The form names its title, way back, field groups, field types, order, defaults, help texts, save, cancel and validation rules. Form types must match the field: `text` and `textarea` for strings, `datetime` for timestamps. The UI specification carries the rules a browser can check. The server always checks every rule. Rules that need stored data, such as uniqueness, run through the resource unique handler after the field checks.

## Query language

Lists accept the Spatie Query Builder format: `filter[name]=…`, `sort=-created_at`, `include=tags`, plus `page` and `per_page`. OpenAPI names each allowed filter as its own query parameter, including `filter[search]`. `moox-api` uses `spatie-laravel-query-builder` 0.1.3 with Laravel Rust 0.7 and typed models. The crate enables `database-postgres` because the query builder requires a Laravel database driver. Only names allowed by the definition are accepted. Nested filters, unknown names, a page whose offset overflows and a page size above the resource maximum are rejected with `422`. Search keeps commas in the value. A single record accepts `include` only. Filters, sorts, `page` and `per_page` on a record are rejected, and the `422` names the offending parameter. Other endpoints accept `GET` only. Other endpoints also require a tenant when the admission requires one.

## Writing

A writable resource accepts `POST` on the collection and `PUT`, `PATCH` and `DELETE` on a record. The write body is `{ "data": { … } }`. Only writable fields are accepted. Create applies form defaults for omitted fields. `PATCH` and `PUT` update the fields that are present. Timestamp fields must parse as timestamps. A successful create returns `201` with `{ "data": { … } }`. A successful update returns `200` with the same shape. A successful delete returns `204`. Resources without a form reject writes with `405`.

## Response format

Lists:

```json
{
  "data": [],
  "meta": {
    "current_page": 1,
    "last_page": 1,
    "per_page": 15,
    "total": 0
  }
}
```

A single record is `{ "data": { … } }`. Client errors use Laravel JSON. `401`, `403`, `404`, `405` and `429` return `{ "message": "…" }`. Invalid query parameters and invalid writes return `422` in the Laravel validation shape:

```json
{
  "message": "This filter is not allowed.",
  "errors": {
    "filter[tenant_id]": ["This filter is not allowed."]
  }
}
```

`moox-api` keeps only the visible fields and allowed includes of the definition. Hidden fields such as `tenant_id` are omitted even if a handler returns them.

## Access

Who may enter sits behind `moox_api::Access`. Without an implementation, every admin request is rejected. `moox-tenancy` admits Super-Admin and Admin. A Super-Admin on the central host may open the built-in documentation endpoints and receives `403` for tenant resources until impersonation. During impersonation the API decides by the Super-Admin, requires the tenant host of the signed-in tenant user, and checks that the account is still active and that the impersonation has not expired. Named permissions stay on the definition until the permission crate enforces them.

Requests are rate limited through the Laravel cache store. Production must use the database or Redis store.

Two crates that claim the same area or the same path stop application start with a clear message. A second boot of the same application in one process keeps its own registry.

## Specifications

OpenAPI and the UI specification are generated from the same definition. The UI specification schema lives in `schema/admin-ui-v1.json`. `GET /api/admin/v1/ui` returns the UI specification. `GET /api/admin/v1/ui-schema` returns that JSON Schema document. Each crate commits `openapi.json` next to its definition. Tests fail when that file is stale. `just openapi-check` compares the committed file with `origin/main` and reports removed paths, removed fields, changed field types, fields that are no longer required, removed parameters and new required parameters. Nested include fields are compared as well. `just client-check` regenerates the admin client and fails when the committed files are stale. utoipa is not wired; OpenAPI is built from the definition.

`GET /api/admin/v1/docs` serves Scalar for Admin and Super-Admin. The page loads the pinned `@scalar/api-reference` standalone build `1.89.0` from `GET /api/admin/v1/docs/scalar.js` on the same origin. The script, its MIT license and third-party notices live in `assets/scalar/`.
