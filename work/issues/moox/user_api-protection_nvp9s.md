---
id: nvp9s
title: Protect apps and APIs before any public exposure
type: feature
status: open
priority: 2
scope: [moox/moox-user]
affects: [moox/moox-permission, moox/moox-admin, moox/moox-jobs, datio/datio-core]
parent:
blocked_by: []
assignee:
github:
---

# Protect apps and APIs before any public exposure

## Description

The APIs are open. Authentication, session hardening and CSRF protection are not in place. Until then, apps must not be reachable from outside.

This work crosses several components. Record the authentication and session design here before implementation.

## Done when

- The server checks every page and every API request.
- Session and CSRF protection are active in production.
- The warning in the root README is removed.
