---
id: f2v0i
title: Provide the API configurator and access for external clients
type: feature
status: open
priority: 5
scope: [moox/moox-api]
affects: [moox/moox-admin, moox/moox-user, moox/moox-permission, moox/moox-tenancy, moox/moox-test, repo/docs]
parent:
blocked_by: [eswoq, x0jb5, ycloa, karc4]
assignee:
github:
---

# Provide the API configurator and access for external clients

## Description

Iteration 3 after the [website definition](api_website_eswoq.md). Administrators open the API for user groups and defined purposes, such as customers, a tax adviser or an ERP system.

It needs [users](user_management_x0jb5.md), [permissions](permission_access-control_ycloa.md) and the [shared admin UI](admin_shared-ui_karc4.md).

### Configurator

- The configurator is generated from the definitions and both specifications. Its settings are stored in the database.
- It is the third layer after crate and TOML and offers only what both allow.
- Settings belong to a client and cover fields, records, filters and actions. Reading and writing are separate.
- It warns when a client may write a resource but lacks a required field.
- Values fixed by the TOML are shown as locked, with the reason.
- Crates can ship profiles for typical clients, such as an ERP system, that are selected and then adjusted.
- The Moox admin can be restricted in the same way. The server enforces it, and nobody can lock out the last administrator.

### Clients

- Each client can have its own route below `/api/custom` and its own OpenAPI specification. The route is a view on the same API and never grants access by itself.
- Server clients use tokens: stored as a hash, shown once, with expiry, rotation and immediate revocation.
- Browser and app clients cannot keep a secret. They are a separate type with few rights.
- Webhooks inform external systems. They are signed and cannot reach internal addresses.

### Protection

- IP allowlists per client, with reliable detection of the real address behind a proxy. They complement tokens and permissions and never replace them.
- Two-factor authentication for everyone who can create clients.
- An audit log of client, time and action, without tokens or personal data.
- A switch that closes all external access at once.

## Open

- Structure below `/api/custom`: how a custom API is named, whether it carries a version, and what happens to its clients when it changes.

## Done when

- Two clients with different fields and records use the same resource through their own routes, and neither reaches the data of the other.
- The configurator shows locked values and missing required fields, and one profile from `moox-test` can be applied and adjusted.
- Tests cover expired, revoked and rotated tokens, addresses outside the allowlist, forged proxy headers and the switch that closes external access.
- Access is written to the audit log before the first external client is admitted.
- An external party has tested the API. Until its findings are resolved, neither external clients nor headless mode are approved for production.
