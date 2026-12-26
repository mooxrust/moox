---
id: eswoq
title: Add the website definition and headless mode to Moox API
type: feature
status: open
priority: 4
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, moox/moox-web, repo/docs]
parent:
blocked_by: [ucdz9]
assignee:
github:
---

# Add the website definition and headless mode to Moox API

## Description

Iteration 2 after [Moox API V1](api_v1_ucdz9.md). Crates get a second definition, the **website definition**. It holds what is needed for publishing and the APIs for areas such as carts, orders and web forms.

It uses the same technical foundation as the admin definition and stays strictly separate from it. It has its own resources and rules, because it serves guests, respects the publication state and offers actions such as adding to a cart.

### Headless mode

- Headless is an operating mode with a switch per area. It is off by default.
- Off: the website API cannot be reached from outside, and the server renders the pages directly.
- On: the released parts of the website API can be reached. Headless is not approved for production before the external test in [iteration 3](api_clients_f2v0i.md).

### Protection

Improve protection step by step along the [OWASP API Security Top 10](https://owasp.org/API-Security/), starting with what guests can reach: limits, spam protection for forms, allowed origins and protection against mass retrieval.

Carts and orders bring their definitions with their own crates, once those exist.

## Done when

- `moox-test` publishes posts through a website definition. Drafts and admin fields never appear in it.
- With headless off, requests from outside are answered as if the API did not exist, while server-rendered pages keep working. Both states are tested.
- A form can be submitted by guests and withstands spam and repeated requests.
- Every OWASP category is recorded as covered, open or not applicable. Unfixed vulnerabilities are not described in the public repository.
