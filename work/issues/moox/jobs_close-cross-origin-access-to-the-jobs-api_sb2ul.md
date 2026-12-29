---
id: sb2ul
title: Close cross-origin access to the Jobs API
type: bug
status: active
priority: 1
scope:
- moox/moox-jobs
affects:
- repo/xtask
parent: nvp9s
blocked_by: []
assignee: alf_grok_moox-jobs_close-cross-origin-jobs-api
github: null
---

# Close cross-origin access to the Jobs API

## Description

The Jobs API answers without a login and Laravel's default CORS policy allows any origin to call paths under api/*. A page on another origin can read Jobs responses in the browser, and a preflight currently permits state-changing POST requests such as queue restart. Same-origin Jobs pages do not need that wildcard. Login for every app remains with API protection. Until then, browsers must not be able to read or trigger Jobs control from another origin, including on a local machine.

## Done when

- Jobs responses and preflights do not send Access-Control-Allow-Origin: *.
- A cross-site POST to a Jobs control route is rejected.
- The standalone Jobs UI can still read and control queues on the same origin.
- Generated apps keep that closed CORS policy after generate.
- The Jobs README describes the browser protection and that login remains with API protection.
