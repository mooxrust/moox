---
id: hrug9
title: Provide an admin panel with login and logout
type: feature
status: open
priority: 2
scope: [moox/moox-admin]
affects: [moox/moox-user, moox/moox-permission]
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Provide an admin panel with login and logout

## Description

Provide the sign-in flow for the shared admin panel. Coordinate session protection with [API security](user_api-protection_nvp9s.md).

## Done when

- Guests visiting a protected page reach login. Authorized users can sign in and return to a permitted page.
- Test invalid credentials, insufficient permissions, session expiry and logout. Previously authenticated pages and requests must require a valid session again after logout.
