---
id: ycloa
title: Enforce roles and permissions across admin and REST
type: feature
status: open
priority: 2
scope: [moox/moox-permission]
affects: [moox/moox-api, moox/moox-tenancy, moox/moox-user, moox/moox-admin]
parent:
blocked_by: []
assignee:
github:
---

# Enforce roles and permissions across admin and REST

## Description

Define how roles grant permissions to users and use the same decisions for admin actions and [REST protection](user_api-protection_nvp9s.md).

## Roles

| Role | May do | State |
| --- | --- | --- |
| Super-Admin | Full admin rights, manages tenancy, later also install and update | Decided |
| Admin | Everything except tenancy and install and update | Decided |
| Further roles | Modelled on WordPress | Not confirmed |

[Moox API V1](api_contract_qil60.md) already distinguishes the first two roles. This issue replaces its simple check with permissions.

## Done when

- An Admin can neither manage tenancy nor grant the Super-Admin role, including to themselves.
- Authorized administrators can grant and revoke roles. Protected actions require an explicit grant on the server.
- Test allowed, denied and revoked access through direct REST requests and admin pages. The UI reflects the same decisions.
