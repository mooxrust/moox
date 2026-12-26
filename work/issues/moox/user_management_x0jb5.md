---
id: x0jb5
title: Manage users in the admin panel
type: feature
status: open
priority: 2
scope: [moox/moox-user]
affects: [moox/moox-admin, moox/moox-permission]
parent:
blocked_by: []
assignee:
github:
---

# Manage users in the admin panel

## Description

Administrators need to manage user accounts without direct database edits.

The roles Super-Admin and Admin are defined in [access control](permission_access-control_ycloa.md#roles) and already checked by [Moox API V1](api_contract_qil60.md). An Admin manages the users of the own tenant and never a Super-Admin.

## Done when

- Authorized administrators can list, create, edit, deactivate and reactivate accounts. Validate required fields and reject duplicate identities.
- Test that deactivation blocks access, including existing sessions, and unauthorized requests cannot read or modify accounts.
