---
id: nvp9s
title: Protect apps and APIs before any public exposure
type: feature
status: open
priority: 2
scope: [moox/moox-user]
affects: [moox/moox-api, moox/moox-tenancy, moox/moox-permission, moox/moox-admin, moox/moox-jobs, datio/datio-core]
parent:
blocked_by: []
assignee:
github:
---

# Protect apps and APIs before any public exposure

## Description

The APIs are open. Authentication, session hardening and CSRF protection are not in place. Until then, apps must not be reachable from outside.

This work crosses several components. Record the authentication and session design here before implementation.

No app runs without a login, including Datio. [Admin login](admin_login_hrug9.md) provides it. Public websites and explicitly opened endpoints are the only exceptions.

Existing routes below `/api` move to the [binding routes](api_v1_ucdz9.md#routes) with this issue.

## Done when

- The list of routes that wait for protection in the route test of [Moox API](api_contract_qil60.md) is empty.
- The server checks every page and every API request.
- Session and CSRF protection are active in production.
- The warning in the root README is removed.
