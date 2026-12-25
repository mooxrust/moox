---
id: hg426
title: Define and implement the multi-tenancy architecture
type: feature
status: active
priority: 2
scope: [moox/moox-tenancy]
affects: [moox/moox-core, moox/moox-jobs, moox/moox-schedule, moox/moox-user, moox/moox-permission, moox/moox-admin, moox/moox-test, moox/moox, moox/moox-central, moox/moox-cloud, moox/moox-build, moox/moox-devops, repo/docs, repo/rust, repo/xtask]
parent:
blocked_by: []
assignee: alf_grok_moox_tenancy-plan
github:
---

# Define and implement the multi-tenancy architecture

## Description

Decide and implement how a Moox platform identifies the current tenant and isolates its data before admin login, user management, permissions and REST access are finalized. Tenants are customers who share one platform.

This design is an interim layer. Laravel Rust 0.5 is not ready for the later target, including a second session guard. The first implementation must still isolate tenants. A later Laravel or Moox change is expected to break parts of this design. Keep the break local: Moox crates read the tenant context from `moox-tenancy`, not from a foreign tenancy package.

Admin login, user management, permissions and API protection should wait on this issue. Tenant CRUD UI follows admin. Moox Scope is a later layer over tenancy and gets its own issue. The [admin themes draft](admin_themes_ftxjg.md) already assumes one server-side tenant source.

Implementation starts only after a human sets this issue `ready`, or after a direct maintainer instruction.

## Done when

- The candidate comparison, chosen path and trade-offs are recorded in this issue.
- A maintainer has approved the design. Tenant resolution, membership, isolation, central work, Super-Admin access and impersonation are defined.
- `moox-tenancy` exists as a complete Moox implementation, and a tenancy installation fails closed without a tenant.
- Both isolation modes work as a fixed operating model. An installation does not switch modes at runtime.
- Admin pages, REST, roles, permissions, caches, queued jobs and scheduled tasks enforce the accepted design.
- Two-tenant tests show that unauthorized reads and writes fail, missing or invalid tenant context cannot bypass isolation, and reused workers do not carry tenant state into the next job.
- Impersonation cannot start unless the central audit and the tenant Activity-Log both record it. The tenant session carries the Super-Admin identity. Returning to the central session works.
- The first Super-Admin is created by the tenancy installation step of the core installer.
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

Moox crates declare tenant tables to `moox-tenancy`. Deleting a tenant removes its rows, files and queued work before the tenant id can be reused. Work for a deleted tenant is rejected.

### Own implementation

`moox-tenancy` is a complete Moox crate. It does not depend on Tenantry, `tenancy-laravel-rust`, `redhaven-tenant-contract` or the Redhaven Spatie adapters.

Moox crates, including later Permission, Media Library and Activitylog wrappers, ask `moox-tenancy` for the current tenant. They do not import a foreign tenancy package.

Without the tenancy crate, there is no tenant context and packages run as today.

`moox-tenancy` owns:

- tenant identity, 1–63 characters
- host resolution
- central, tenant and outside states
- entering a tenant for jobs, schedule and installers
- listing tenants and rejecting deleted tenants
- tenant table registration and delete cleanup
- Super-Admin central host from config or env
- the tenancy installation step, including the first Super-Admin

### Installer

Moox Rust gets a core installer, as Moox PHP has `moox:install`. The installer lives in `moox-core`. Crates extend it with their own installation steps.

The first Super-Admin is created by the tenancy installation step, not by a seeder hidden in a blueprint. The installer lives in `moox-core`.

### Jobs, schedule, cache

One worker and one scheduler per platform remain the default, not a hard rule. On a tenancy installation, queues, jobs, scheduled tasks and caches are tenant-bound. A worker starts outside a tenant and enters the tenant of the job. Reused workers must not keep the previous tenant.

Laravel Rust 0.5 has no hook around every job. A tenant job therefore carries its tenant id in the payload and attaches `bind_tenant` middleware. Laravel context is copied into the job for logs. The payload id is the source of truth. A tenant job without a tenant id fails. Jobs carry model ids and load the model in `handle`, because the worker restores models before middleware. `failed` runs without middleware and enters the payload tenant itself.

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

The Super-Admin login host has no tenant. Config or env sets that host.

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
| tenancy-laravel-rust | Stronger isolation: unknown host 404, RLS with `FORCE`, startup abort for superuser. Does not speak a Moox-owned API. Mixed schema/database per tenant conflicts with a fixed operating model. |
| Tenantry + tenant-adapters | Same isolation as Tenantry. Adapters do not close Tenantry's holes. |
| Own crate + tenant-adapters | Rejected. The maintainer chose a complete own implementation. |
| Own crate only | Chosen. `moox-tenancy` holds the Moox gates. Moox writes its own tenant layer for Permission, Media and Activitylog when those crates exist. |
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
| Moox PHP installs packages through `moox:install` in `moox/core` | Verified | local Moox PHP `packages/core` |
| Moox Rust has no installer and no `moox-core` crate | Superseded | `moox-core` and `moox-tenancy` now exist on this branch |
| Candidate isolation claims | Reviewed, not executed | candidate source and docs |
| Shared-database RLS and database-per-tenant both work in Moox | Verified in crate tests | `cargo test -p moox-tenancy` on this branch, including shared mode without a test transaction, parallel database-mode logins, 5xx rollback and foreign-database refusal |
| Database-per-tenant needs a separate remote test instance | False | Local tests create and drop `moox_tenant_*` databases with the `CREATEDB` role |

Repository state used for this draft: `main` `8a52d45`. Implementation is on `alf_grok_moox_tenancy-plan` from claim `71f2656`.

## Implementation

Shipped on this branch:

- `moox-core` installer with `moox:install --only/--skip`
- `moox-tenancy` host resolution, shared RLS, database-per-tenant, Super-Admin install, impersonation consume/banner/return, payload-bound job middleware, `for_each_tenant`, `cache_key` and tenant delete cleanup of queue payloads
- Tenant work uses a task-local database connection and a shared-mode transaction. Administration routes require login. The installer fails closed when RLS cannot be applied.
- Tenant entry is scoped through `within_tenant` and `within_central`. Shared-mode 5xx responses roll back. Disabled sessions are rejected. Tenant user creation stays closed until a permission exists. Database-per-tenant refuses a foreign database and keeps a tenant down until setup finishes.
- `moox-test` posts and tags keep a slug unique per tenant and write `tenant_id` from the current tenant. `post_tag` attach writes `tenant_id`. Tenant tables are registered before RLS boot.
- `moox-test` blueprint loads Core and Tenancy and connects as `moox_tenancy`
- Platform and crate tenancy marks live in [`work/scopes.md`](../../scopes.md)
- Tenant databases belong to one installation id. Provision records that work in the central database, writes the owner marker before migrate, adopts an unmarked database only for that recorded provision when the database has no user objects, types, large objects or extra extensions, and drops only a database the same operation created. An incomplete provision can be resumed or deleted only when that same emptiness is established. A failed create removes the incomplete tenant row and leaves a pre-existing database in place. A failed tenant entry restores the caller context.
- Nested `within_central` in database mode binds the central connection and restores the tenant database afterwards. Database-per-tenant mode registers `moox_tenancy_central` as the default connection before the manager is built, so refresh and install use the migrated central database.
- A later installation can boot against an existing Laravel `users` table. Serving stays closed until `migrate` and `moox:install --only=tenancy` finish, including after a restart. An installation that already has a Super-Admin receives the completion mark. The upgrade drops the global `users_email_unique` constraint and keeps uniqueness per tenant.
- `moox-central` and `moox-cloud` start in `database` mode. `moox-build` starts in `shared` mode. `moox` and `moox-devops` start without tenancy. Later installation is tested once per mode against a Laravel `users` table that exists before boot.

Still open against done-when, tracked in [jn8nj](tenancy_follow-up_jn8nj.md):

- Admin pages, REST protection, roles and permissions wait on those crates
- Permission, Media and Activitylog wrappers wait on those crates
- Other crates' jobs must carry `tenant_id` and attach `bind_tenant`; Laravel 0.5 has no global job middleware
- A later Moox audit crate does not exist yet; impersonation currently writes `moox_tenancy_audit` and the tenant Activity-Log
- Tenant delete removes rows and database queue payloads. Redis payloads and tenant files wait on those stores
- Interrupted recovery still enumerates catalog categories. Binding resume and drop to the created `pg_database.oid` waits in jn8nj
- Concurrent `create_tenant` can join an in-progress provision. A per-tenant lock around create and delete waits in jn8nj
- Remember-me, default impersonation duration and later `moox-devops` loading stay open

## Measuring stick

The two rejected candidates remain the measuring stick. Candidate suites were not executed locally. This comparison uses the [tenancy-laravel-rust feature table](https://crates.io/crates/tenancy-laravel-rust), Tenantry docs, and the Moox crate tests on this branch.

| Feature | Moox `moox-tenancy` | tenancy-laravel-rust 0.24.0 | Tenantry 0.15.0 |
| --- | --- | --- | --- |
| Laravel Rust 0.5 | yes | yes | yes |
| Domain or subdomain | yes | yes | yes |
| Unknown host fails closed | yes, 404 | yes | unknown host can run centrally without `require_tenant` |
| Shared database | PostgreSQL RLS with `FORCE` | PostgreSQL RLS | SQL guard with documented holes |
| Database per tenant | yes, fixed mode | yes, default; mixed schema/database allowed | yes |
| Runtime mode switch | no | isolation setting | both modes can coexist |
| Startup refuse RLS bypass role | yes | yes | no |
| Tenant-bound jobs | payload `tenant_id` + `bind_tenant` | opt-in `TenantAware` | opt-in `in_tenant` |
| Tenant-bound cache keys | `cache_key` | tenant cache stores | `key()` helper |
| Schedule per tenant | `for_each_tenant` | tenant commands | migrate/seed each tenant |
| Super-Admin central host | yes | central routes | central application |
| Impersonation | token, session actor, banner, return, audit before login | yes | yes |
| Same email in two tenants | yes, after the users upgrade drops `users_email_unique` | depends on user model | depends on user model |
| Tenant delete removes queued database jobs | yes | teardown helpers | tenant delete |
| PostgreSQL schema per tenant | no, not in the Moox gates | yes | no |
| Path, header, cookie identification | no, host only | yes | yes |
| Own Moox API, no foreign tenancy crate | yes | no | no |

Moox meets its own gates. It does not copy every candidate feature. Schema-per-tenant, mixed isolation and extra identification methods stay out because the accepted design is a fixed shared or database mode and host identification.

## Risks

| Risk | Consequence | Precaution |
| --- | --- | --- |
| App still connects as `postgres` | RLS does not apply | non-superuser role and startup check |
| Laravel 0.5 one session guard | Super-Admin cannot keep a second model yet | interim `User` carrier; isolate login in `moox-user` |
| No Spatie crates in this repository yet | Permission, Media and Activitylog isolation cannot be finished here | keep tenant context in `moox-tenancy`; finish those wrappers with their crates |
| Installer and tenancy land together | Super-Admin creation has no host | `moox-core` owns the installer; tenancy adds its install step |
| Later Laravel guards or a replacement tenancy package | this design breaks | keep the break in tenancy and user login |
| Tenant delete races | leftover rows, files or jobs | delete tenant data before id reuse; reject deleted tenants |

## Decisions

### Decided

- Tenants are customers on one platform.
- Tenancy is its own crate. Scope: `moox/moox-tenancy`.
- Tenancy belongs to crates, not apps. Moox crates are tenancy-capable. Datio crates are not.
- A later installation may add tenancy to an old platform.
- Shared database and database per tenant are both supported as a fixed operating model. No runtime switch.
- Shared mode needs a non-superuser database role. A startup safety check is wanted. Shared-database installations refuse to start when the app role can bypass RLS.
- The current tenant is resolved from domain or subdomain.
- Users belong to a tenant. The same email may exist in two tenants.
- Jobs and Schedule are tenant-bound on a tenancy installation. One worker or scheduler per platform is the default, not a hard rule.
- Laravel 0.5 has no global job middleware. A tenant job carries its tenant id in the payload and attaches `bind_tenant`. Context is for logs. The payload id is the source of truth.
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
- Tenancy is a complete own implementation. No Tenantry, no `tenancy-laravel-rust`, no Redhaven contract, no tenant-adapters.
- The Super-Admin login host is set by config or env.
- The first Super-Admin is created by the tenancy installation step.
- Moox Rust gets a core installer like Moox PHP. Crates extend that installer.
- The installer lives in `moox-core`.

### Proposed

- Block admin login, user management, permissions and API protection on this issue.
- Env names: `MOOX_TENANCY_MODE`, `MOOX_TENANCY_CENTRAL_HOST`.

### Open

Moved to [jn8nj](tenancy_follow-up_jn8nj.md):

1. Remember-me for Super-Admin and tenant users.
2. Default impersonation session duration.
3. Whether `moox-devops` later loads tenancy always, with single-tenant meaning one tenant.

## Sources

- [Laravel Rust authentication](https://laravel.com/rust/docs/authentication)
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
