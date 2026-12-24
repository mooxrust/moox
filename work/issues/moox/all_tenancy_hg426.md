---
id: hg426
title: Define and implement the multi-tenancy architecture
type: feature
status: open
priority: 2
scope: [moox/*]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Define and implement the multi-tenancy architecture

## Description

Decide how Moox identifies the current tenant and isolates its data before finalizing admin login, user management, permissions and REST access. The [admin themes draft](../../plans/moox/admin_themes.md) already anticipates tenant-specific settings.

## Candidates to review

- [laravel-tenancy-rs](https://crates.io/crates/laravel-tenancy-rs)
- [laravel-tenancy](https://crates.io/crates/laravel-tenancy)
- [Search crates.io for Laravel tenancy alternatives](https://crates.io/search?q=laravel%20tenancy)

## Done when

- Compare available candidates for Laravel Rust compatibility, maintenance, licensing and isolation guarantees. Record the choice and its trade-offs in an architecture plan.
- Obtain plan acceptance before implementation. Define tenant resolution, membership, switching, data isolation and which operations may run without a tenant.
- Enforce the accepted design across admin pages, REST endpoints, roles, permissions, caches, queued jobs and scheduled tasks.
- Test with two tenants that unauthorized reads and writes fail, missing or invalid tenant context cannot bypass isolation, and reused workers do not carry tenant state into the next job.
