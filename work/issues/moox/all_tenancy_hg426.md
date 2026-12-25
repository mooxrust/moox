---
id: hg426
title: Define and implement the multi-tenancy architecture
type: feature
status: open
priority: 2
scope: [moox/*]
affects: []
parent:
blocked_by: []
assignee:
github:
---

# Define and implement the multi-tenancy architecture

## Description

Decide and implement how a Moox platform identifies the current tenant and isolates its data before admin login, user management, permissions and REST access are finalized. Tenants are customers who share one platform.

This design is an interim layer. Laravel Rust 0.5 is not ready for the later target, including a second session guard. The first implementation must still isolate tenants. A later Laravel or Moox change is expected to break parts of this design. Keep the break local: Moox crates and Spatie adapters read the tenant contract, not a foreign tenancy package.

Admin login, user management, permissions and API protection should wait on this issue. Tenant CRUD UI follows admin. Moox Scope is a later layer over tenancy and gets its own issue. The [admin themes draft](admin_themes_ftxjg.md) already assumes one server-side tenant source.

Implementation starts only after a human sets this issue `ready`, or after a direct maintainer instruction. Until `moox/moox-tenancy` is added to [`work/scopes.md`](../../scopes.md), the scope stays `moox/*`.

## Done when

- The candidate comparison, chosen path and trade-offs are recorded in this issue.
- A maintainer has approved the design. Tenant resolution, membership, isolation, central work, Super-Admin access and impersonation are defined.
- `moox-tenancy` exists, speaks `redhaven-tenant-contract`, and a tenancy installation fails closed without a tenant.
- Both isolation modes work as a fixed operating model. An installation does not switch modes at runtime.
- Admin pages, REST, roles, permissions, caches, queued jobs and scheduled tasks enforce the accepted design.
- Two-tenant tests show that unauthorized reads and writes fail, missing or invalid tenant context cannot bypass isolation, and reused workers do not carry tenant state into the next job.
- Impersonation cannot start unless the central audit and the tenant Activity-Log both record it. The tenant session carries the Super-Admin identity. Returning to the central session works.
- Datio platforms and crates run without the tenancy crate.

## Design

### Boundary

A crate either supports tenancy or it does not. Moox crates are tenancy-capable and still run without the tenancy crate. Datio crates are not tenancy-capable.

Tenancy is crate composition, not an app property. A later installation may add tenancy to an old platform. Current intended hosts: `moox-central`, `moox-cloud`, `moox-build`, `moox-test`. `moox-devops` may stay single-tenant or become multi-tenant later. `datio-central` and Datio workers stay without tenancy.

On a tenancy installation, work that is not explicitly central requires a tenant. Unknown hosts fail closed. Central work is tenant lifecycle, platform settings, Super-Admin login and impersonation start.

The current tenant never comes from a form field, query parameter or UI request. The server resolves it from the host: a domain or subdomain mapped to an immutable tenant key.

The same email may exist in two tenants. Uniqueness is per tenant. Login happens on the tenant host.

### Isolation

Both modes exist. Each installation chooses one and keeps it.

| Mode | Data | App database role |
| --- | --- | --- |
| Shared database | one database, `tenant_id`, PostgreSQL RLS with `FORCE` | not a superuser and not `BYPASSRLS` |
| Database per tenant | central database plus one database per tenant | tenant connection for tenant data; central connection for platform data |

Database per tenant is preferred if RLS becomes too expensive. Blueprints currently connect as `postgres`. Shared mode must refuse to start when the app role can bypass RLS.

Tenant tables are declared through the contract (`tenant_table!`). Deleting a tenant removes its rows, files and queued work before the tenant id can be reused. Work for a deleted tenant is rejected.

### Contract and packages

Proposed path: `moox-tenancy` implements tenancy and speaks [`redhaven-tenant-contract`](https://crates.io/crates/redhaven-tenant-contract) 1.0.1 (`links = redhaven_tenant`). Moox crates, `moox-admin` and the Spatie adapters ask that contract for the current tenant. They do not import Tenantry or `tenancy-laravel-rust`. This path is not approved yet.

Without the tenancy crate, `tenancy()` is absent and packages run as today.

The contract surface this crate must provide:

- `tenancy()`, `current()`, `enter()`, `tenant_table!`
- `Tenancy::list`, `run`, `hold`, `connection`, `visits`
- states `Current`, `Central`, `Outside`
- tenant ids 1–63 characters, because media files live under `tenants/<id>/`
- `Outside` rejected once tenancy is linked
- `run` for a deleted tenant returns `Gone`, including in shared-database mode

Spatie Permission, Media Library and Activitylog become tenant-aware through the Redhaven adapters, not through a second Moox tenant layer. `moox-permission` uses only the adapter APIs. Known adapter gaps stay in scope until closed: unscoped `HasRoles`, `cached_permission_names` listing every tenant, media jobs without a tenant, and work continuing after delete in one-database mode (RT-1).

### Jobs, schedule, cache

One worker and one scheduler per platform remain the default, not a hard rule. On a tenancy installation, queues, jobs, scheduled tasks and caches are tenant-bound. A worker starts outside a tenant and enters the tenant of the job. Reused workers must not keep the previous tenant.

A central jobs overview may exist. Executing tenant work happens in that tenant.

### Super-Admin and login

Super-Admin is the platform operator. It is not a tenant role and not Moox Central.

Super-Admin may create, manage, take down and delete tenants, and may change platform settings. Super-Admin may not read or change tenant data without impersonation.

Laravel Rust 0.5 has one session guard for one Authenticatable type. A second `auth.session()` panics. `RequestGuard` is for stateless tokens. `login` and `logout` need the session guard. The session stores only the user id and fingerprint.

Interim carrier, until Laravel can run a second session guard:

- The one session guard stays on `User`.
- Super-Admin is the same type `User`, stored centrally, with no tenant.
- Tenant users belong to the tenant: one `users` table with `tenant_id` in shared mode, or `users` in the tenant database.
- A session is bound to the central host or to one tenant host. A Super-Admin session is not valid on a tenant host. Cookies are host-only.
- In database-per-tenant mode, Super-Admin login looks up the central store. The guard must not search the tenant database.

The earlier target remains: own table, own model, no roles, own login. That target returns when Laravel can authenticate a second session user type. The change should stay in `moox-user` and central login.

Super-Admin login uses a host without a tenant: the main domain or a reserved subdomain.

### Impersonation

Every Super-Admin may impersonate every tenant user, including locked or deactivated users. The impersonated session has that user's full rights.

The token and the session are time-limited. Session duration is a setting.

The tenant sees the impersonation in the Activity-Log. A banner stays visible during the session. The session ends by logout or by the banner action that returns to the central session. The central session survives so that return works. During impersonation the session carries the Super-Admin identity.

No impersonation login starts unless the central platform audit and the tenant Activity-Log have both been written. A reason or ticket is optional now and a later extension.

## Candidates

Quality gates: Laravel Rust 0.5, domain or subdomain, both isolation modes as a fixed model, tenant-bound jobs and cache, fail closed without a tenant, PostgreSQL, MIT, isolation tests. After quality: how fast Laravel updates are followed, then adoption, then maintainer reliability. Drop-in replacement is checked only after a candidate is chosen. It was not checked here.

Candidate test suites were not executed locally. The comparison uses crates.io, source, docs and published CI as of 2026-12-25. Versions: `tenancy-laravel-rust` 0.24.0, `redhaven-tenantry` 0.15.0, `laravel-tenancy-rs` 0.7.0, `laravel-rust-multi-tenant` 0.6.0, `redhaven-tenant-contract` 1.0.1, Spatie adapters 0.1.3.

| Path | Result |
| --- | --- |
| Tenantry | Domain and both modes, speaks the contract. Shared mode is an SQL guard with documented holes. Unknown hosts can run centrally without `require_tenant`. Package tables are deleted, not guarded. |
| tenancy-laravel-rust | Stronger isolation: unknown host 404, RLS with `FORCE`, startup abort for superuser. Does not speak the contract. Mixed schema/database per tenant conflicts with a fixed operating model. |
| Tenantry + tenant-adapters | Same isolation as Tenantry. Adapters do not close Tenantry's holes. |
| Own crate + tenant-adapters | `moox-tenancy` holds the Moox gates and speaks the contract. Adapters cover Spatie. Later a foreign package can sit underneath if it speaks the contract and holds the gates. |
| Own crate only | Same isolation work, plus a second tenant layer for Permission, Media and Activitylog. |
| laravel-tenancy-rs | Laravel 0.5 candidate; weaker fit than the two reviewed in depth. |
| laravel-tenancy | Named in the original issue. Not among the 0.5 candidates reviewed in depth. |
| laravel-rust-multi-tenant | Database per tenant only. Dropped while shared mode stays required. |

## Evidence

| Statement | State | Basis |
| --- | --- | --- |
| Laravel Rust 0.5 has one session guard | Verified in source | `laravel-rust-http` 0.5.0 `AuthConfig::session`; [authentication docs](https://laravel.com/rust/docs/authentication) |
| Blueprints connect as `postgres` | Verified | blueprint `env.example` files |
| Generated apps register one `User` session guard | Verified | blueprint `app.rs` |
| Jobs and Schedule run one worker or scheduler per platform by default | Verified | crate READMEs |
| `moox-tenancy` is not a registered scope | Verified | `work/scopes.md` |
| Candidate isolation claims | Reviewed, not executed | candidate source and docs |
| Shared-database RLS and database-per-tenant both work in Moox | Assumed | not built |

Repository state used for this draft: `main` `8a52d45`.

## Risks

| Risk | Consequence | Precaution |
| --- | --- | --- |
| App still connects as `postgres` | RLS does not apply | non-superuser role and startup check |
| Laravel 0.5 one session guard | Super-Admin cannot keep a second model yet | interim `User` carrier; isolate login in `moox-user` |
| Adapter gaps | permission or media leaks across tenants | use only adapter APIs; close listed gaps before `done` |
| Young foreign crates | a hard dependency would be expensive | contract boundary; own crate holds the gates |
| Later Laravel guards or a replacement tenancy package | this design breaks | keep the break in tenancy and user login |
| Tenant delete races | leftover rows, files or jobs | delete tenant data before id reuse; reject deleted tenants |

## Decisions

### Decided

- Tenants are customers on one platform.
- Tenancy is its own crate. Proposed scope name: `moox/moox-tenancy`.
- Tenancy belongs to crates, not apps. Moox crates are tenancy-capable. Datio crates are not.
- A later installation may add tenancy to an old platform.
- Shared database and database per tenant are both supported as a fixed operating model. No runtime switch.
- Shared mode needs a non-superuser database role. A startup safety check is wanted. Shared-database installations refuse to start when the app role can bypass RLS.
- The current tenant is resolved from domain or subdomain.
- Users belong to a tenant. The same email may exist in two tenants.
- Jobs and Schedule are tenant-bound on a tenancy installation. One worker or scheduler per platform is the default, not a hard rule.
- Database per tenant is preferred if RLS becomes too expensive.
- Nothing on a tenancy installation runs without a tenant, except explicit central work. Datio workers never need tenancy.
- Super-Admin creates, manages, takes down and deletes tenants, and maintains platform settings.
- Super-Admin does not see or change tenant data without impersonation.
- Impersonation exists for every Super-Admin, every tenant user, with full rights of that user, including locked or deactivated users.
- Impersonation token and session are time-limited. Duration is a setting.
- The tenant sees impersonation in the Activity-Log and in a banner. End by logout or banner return.
- Impersonation audit must be solid. No login without written audit. Central audit plus tenant Activity-Log. The session carries the Super-Admin identity. The central session survives. Cookies are host-only.
- A reason or ticket is optional now.
- Laravel Rust 0.5 cannot run two session guards. Moox lives with that limit for the first tenancy.
- Super-Admin stays conceptually separate: central host, own login, no tenant role.
- Interim Super-Admin carrier: same `User` type, stored centrally, one session guard. Own table and own model return when Laravel can do that.
- Current tenancy is not the final solution. Build it so a later break stays local.
- Tenant CRUD UI follows admin.
- Moox Scope is a later layer over tenancy, with its own issue.

### Proposed

- Build `moox-tenancy` and speak `redhaven-tenant-contract`. Use the Redhaven Spatie adapters. Do not adopt Tenantry or `tenancy-laravel-rust` as the tenancy package.
- Register scope `moox/moox-tenancy` and move this issue onto that scope.
- Block admin login, user management, permissions and API protection on this issue.

### Open

1. Super-Admin login host: main domain or reserved subdomain.
2. Remember-me for Super-Admin and tenant users.
3. How the first Super-Admin is created.
4. Default impersonation session duration.
5. Whether `moox-devops` later loads tenancy always, with single-tenant meaning one tenant.
6. Maintainer approval of the proposed package path before implementation.

## Sources

- [Laravel Rust authentication](https://laravel.com/rust/docs/authentication)
- [redhaven-tenant-contract](https://crates.io/crates/redhaven-tenant-contract)
- [Tenantry](https://redhaven-oss.dev/tenantry/)
- [tenant-adapters](https://github.com/redhaven-oss/tenant-adapters)
- [tenancy-laravel-rust](https://sitefinitysteve.github.io/tenancy-laravel-rust/)
- [laravel-tenancy-rs](https://crates.io/crates/laravel-tenancy-rs)
- [laravel-rust-multi-tenant](https://crates.io/crates/laravel-rust-multi-tenant)
- [Admin themes](admin_themes_ftxjg.md)
- [Shared admin UI](admin_shared-ui_karc4.md)
- [Admin login](admin_login_hrug9.md)
- [User management](user_management_x0jb5.md)
- [API protection](user_api-protection_nvp9s.md)
- [Permissions](permission_access-control_ycloa.md)
