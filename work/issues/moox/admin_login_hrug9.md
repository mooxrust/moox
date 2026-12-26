---
id: hrug9
title: Provide an admin panel with login and logout
type: feature
status: open
priority: 2
scope: [moox/moox-admin]
affects: [moox/moox-user, moox/moox-permission, datio/datio-core]
parent:
blocked_by: []
assignee:
github:
---

# Provide an admin panel with login and logout

## Description

Provide the sign-in flow for the shared admin panel. Coordinate session protection with [API security](user_api-protection_nvp9s.md).

The maintainer decided that every app has a login, including Datio. Only public websites and explicitly opened endpoints, such as the login itself and the health check, answer without one. Datio does not use `moox-tenancy`, which has the only login today, so the login must also work without that crate.

## Done when

- An app with `moox-tenancy` and a Datio app without it both use this login.

- Guests visiting a protected page reach login. Authorized users can sign in and return to a permitted page.
- Test invalid credentials, insufficient permissions, session expiry and logout. Previously authenticated pages and requests must require a valid session again after logout.
