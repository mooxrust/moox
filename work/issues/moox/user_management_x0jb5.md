---
id: x0jb5
title: Manage users in the admin panel
type: feature
status: open
priority: 2
scope: [moox/moox-user]
affects: [moox/moox-admin, moox/moox-permission]
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Manage users in the admin panel

## Description

Administrators need to manage user accounts without direct database edits.

## Done when

- Authorized administrators can list, create, edit, deactivate and reactivate accounts. Validate required fields and reject duplicate identities.
- Test that deactivation blocks access, including existing sessions, and unauthorized requests cannot read or modify accounts.
