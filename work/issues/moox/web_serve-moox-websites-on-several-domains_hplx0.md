---
id: hplx0
title: Serve Moox websites on several domains
type: feature
status: open
priority: 6
scope: [moox/moox-web]
affects: [moox/moox-test, repo/docs]
parent:
blocked_by: [mew9a]
assignee:
github:
---

# Serve Moox websites on several domains

## Description

`moox-web` routing includes delivery on several domains. The domain contract is not decided. This issue records the open questions. Implementation waits until those questions are answered.

The root README names Valkey or Redis for multi-domain permalink lookups. That is a target, not a current implementation.

## Open

- How a request is mapped from host name to site and theme.
- Whether one site can have several domains, and which domain is canonical.
- How local development domains such as `moox-test.test` relate to production domains.
- How cookies, cache keys and redirects behave across domains.
- How an unknown domain is answered.

## Done when

- The open multi-domain questions are recorded.
- A decided domain contract can select the site and theme for a request.
