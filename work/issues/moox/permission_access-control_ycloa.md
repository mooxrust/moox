---
id: ycloa
title: Enforce roles and permissions across admin and REST
type: feature
status: open
priority: 2
scope: [moox/moox-permission]
affects: [moox/moox-user, moox/moox-admin]
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Enforce roles and permissions across admin and REST

## Description

Define how roles grant permissions to users and use the same decisions for admin actions and [REST protection](user_api-protection_nvp9s.md).

## Done when

- Authorized administrators can grant and revoke roles. Protected actions require an explicit grant on the server.
- Test allowed, denied and revoked access through direct REST requests and admin pages. The UI reflects the same decisions.
