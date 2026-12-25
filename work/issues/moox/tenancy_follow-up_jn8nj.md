---
id: jn8nj
title: Finish tenancy work that waits on later crates and open decisions
type: feature
status: open
priority: 4
scope: [moox/moox-tenancy]
affects: [moox/moox-core, moox/moox-jobs, moox/moox-schedule, moox/moox-user, moox/moox-permission, moox/moox-admin, moox/moox-test, moox/moox, moox/moox-devops]
parent: hg426
blocked_by: []
assignee:
github:
---

# Finish tenancy work that waits on later crates and open decisions

## Description

[hg426](tenancy_architecture_hg426.md) ships the Moox tenancy crate, installer, host isolation, both operating modes, payload-bound jobs, impersonation and tenant delete cleanup. The remaining done-when items wait on crates that do not exist yet, on a later Moox audit crate, or on decisions that still need a maintainer. Cache enforcement, tenant file isolation, tenant migrations for existing databases, a stored operating mode, a visible impersonation banner, a job dispatch guard, scheduler isolation, session or cookie isolation, in-flight tenant delete, recovery bound to the created database OID, and a per-tenant lock around create and delete also remain.

This issue holds that leftover work. It does not reopen the Eigenbau decision.

## Done when

- Admin pages, REST protection, roles and permissions enforce the accepted tenancy design once those crates exist.
- Permission, Media Library and Activitylog wrappers read the current tenant from `moox-tenancy`.
- Every tenant job in later crates carries `tenant_id` and attaches `bind_tenant`.
- Impersonation and other tenant-sensitive actions write through the later Moox audit crate, while the current `moox_tenancy_audit` and Activity-Log records stay the source until that crate exists.
- Redis queue payloads for a deleted tenant are removed when a platform uses the Redis queue driver.
- Tenant files are isolated and removed when a tenant is deleted, once tenant storage exists.
- Super-Admin uses its own table and model when Laravel Rust can run a second session guard.
- A maintainer has decided remember-me, the default impersonation duration, and whether `moox-devops` later loads tenancy.
- Cache access on a tenancy installation is tenant-bound.
- Existing tenant databases receive later migrations.
- An installation stores its operating mode.
- Impersonation shows a visible banner in the tenant UI.
- Job dispatch fails closed when a tenant job has no tenant.
- The scheduler isolates tenant work.
- Sessions and cookies stay isolated per tenant host.
- Deleting a tenant while a request or job is in flight leaves no usable leftover tenant state.
- Interrupted tenant recovery resumes or drops a database only when the stored `pg_database.oid` still matches the database this installation created, in addition to the emptiness check.
- Creating or deleting a tenant holds a per-tenant lock for the whole provision or delete, so a concurrent create is not treated as an interrupted provision.
- Later installation of tenancy onto `moox` and `moox-devops` is verified on those generated platforms.

## Open

1. Remember-me for Super-Admin and tenant users.
2. Default impersonation session duration. The current default is 15 minutes.
3. Whether `moox-devops` later loads tenancy always, with single-tenant meaning one tenant.
