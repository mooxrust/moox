# Moox Tenancy

Complete Moox tenancy crate. Register `moox_core::CoreProvider` and `moox_tenancy::TenancyProvider` in the application `app.rs`. Register the session guard with `moox_tenancy::Users`.

Datio platforms do not load this crate.

## Identification

The server resolves the tenant from the request host. A domain or subdomain maps to an immutable tenant id of 1–51 characters, so `moox_tenant_` plus the id stays within the PostgreSQL identifier limit. Unknown hosts fail closed. `/up` stays reachable.

The Super-Admin host comes from `MOOX_TENANCY_CENTRAL_HOST`. A Super-Admin session is valid only on that host. Cookies stay host-only while `SESSION_DOMAIN` is unset. A signed-in session is bound to the host that created it. A request that presents that session on another host is rejected and does not end the original session. A signed-in session without a stored host is ended, so login and logout remain possible. Every login path must store `moox.session_host` on the session.

Tenant users carry an `admin` mark. The admin API admits Super-Admin and Admin. During impersonation it also requires the tenant host of the signed-in tenant user. Tests create an Admin with `users_create_admin_for_test`.

Login uses Laravel Rust `attempt`, which allows five attempts per minute per login and client network. A throttled JSON client receives `429`. The counter is not tenant-aware: failed attempts for an email on one tenant also throttle that email on other tenants and the central host for clients in the same network.

## Isolation

`MOOX_TENANCY_MODE` is `shared` or `database`. An installation keeps the mode it starts with. A later installation may add tenancy to an existing Laravel database. `migrate` upgrades the schema, including scoped email uniqueness, and `moox:install --only=tenancy` finishes the upgrade. Until that installer step finishes, normal serving fails closed. The completion mark lives in `moox_tenancy_settings` and survives a restart. An installation that already has a Super-Admin is treated as complete and receives that mark.

| Mode | Behaviour |
| --- | --- |
| `shared` | One database, `tenant_id`, PostgreSQL RLS with `FORCE`. The app role must not be a superuser and must not have `BYPASSRLS`. |
| `database` | Central database plus one database per tenant. Tenant work uses a task-local tenant connection. Super-Admin lookup uses the central store. |

Moox crates declare tenant tables with `register_table` during provider `register`, before tenancy `boot` applies RLS. Shared mode applies RLS inside the tenant transaction. A registered table without `tenant_id` keeps serving closed until `migrate` and `moox:install --only=tenancy` finish the upgrade. The same email may exist in two tenants. The same tenant rejects a duplicate email. Shared-mode HTTP rolls back the request transaction when the response is 5xx. Tenant work uses `within_tenant` or `within_central` and restores the caller context afterwards. Deleting a tenant takes it down, removes its rows, impersonation tokens and queued `jobs` / `failed_jobs` payloads, then frees the id. Creating a tenant keeps it down until setup succeeds. Database-per-tenant mode refuses an existing database that this installation does not own. It adopts an unmarked database only when this installation recorded that provision and the database has no user objects, types, large objects or extra extensions. An incomplete provision can be resumed or deleted only when that same emptiness is established. If emptiness cannot be established, the database stays in place. Failed setup drops only a database that the same operation created. An outer tenant-create rollback removes the incomplete tenant row and leaves an existing database in place. A failed tenant entry restores the caller context. Database-per-tenant mode registers `moox_tenancy_central` as the default connection so migrate, refresh and install use the central database. The queue stays on that connection: set `DB_QUEUE_CONNECTION` and `DB_QUEUE_FAILED_CONNECTION` to `moox_tenancy_central`.

## Super-Admin and impersonation

Until Laravel Rust can run a second session guard, Super-Admin is the same `User` type, stored centrally, with no tenant.

The first Super-Admin is created by `moox:install` from `MOOX_TENANCY_SUPER_ADMIN_EMAIL` and `MOOX_TENANCY_SUPER_ADMIN_PASSWORD`.

Every Super-Admin may impersonate every tenant user, including disabled users. Normal login rejects a disabled user. A later request with a disabled session is rejected unless impersonation is active. Tenant user creation stays closed until a permission model exists. Start writes the central audit and the tenant Activity-Log first, then issues a one-time token for the tenant host. Consume accepts the token only on that tenant host. Consume and stop write the same two logs. The session duration is `MOOX_TENANCY_IMPERSONATION_MINUTES`. The tenant session carries the Super-Admin id and shows a banner. Logout or `/tenancy/impersonate/stop` ends the tenant session and returns to the central host with the request scheme. The central session stays on the central host. The current central and activity tables live in `moox-tenancy` until a Moox audit crate exists.

## Jobs, schedule, cache

A tenant job carries its `tenant_id` in the payload and attaches `bind_tenant`. Laravel context is copied into the job for logs. The worker starts outside a tenant and runs `handle` inside `within_tenant`. A tenant job without a tenant id fails. Jobs carry model ids, then load the model in `handle`. `failed` also runs inside `within_tenant`. `for_each_tenant` runs scheduled work once per tenant. `cache_key` prefixes cache keys with the current tenant.

## Local database role

Shared mode refuses to start as `postgres`. Create a non-superuser role without `BYPASSRLS` and point `DATABASE_URL` at it. A tenant database belongs to one installation. The central database stores a stable installation id and a provision record, and the tenant owner marker stores the same installation id. Database-per-tenant tests use unique tenant ids per run, refuse to replace an existing database, and drop only databases that run created. That role needs `CREATEDB`.
