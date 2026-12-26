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

The website API uses `/api/web/v1/<area>/…`, as fixed in the [routes](api_v1_ucdz9.md#routes).

### Visibility of fields

- The definition offers, for each field, whether it is public, visible after login or off. Example: one shop shows prices to everyone, one never, and one only after login. All three use the same crate.
- The server decides. A field that needs a login is delivered empty with the reason, so the website can show a hint. A field that is off does not exist in the API or its specification.
- Structured data for search engines and product feeds follow the same rule.
- Pages are cached without values that depend on the visitor. Those are loaded separately and never enter the shared cache.

### Customer login

Customers of a website are not Moox users. Their login applies only to the website and never opens the admin API.

This issue defines only an interface that answers whether a visitor is signed in and which customer it is. `moox-test` implements it with test customers. Real customer accounts need a crate of their own, which is neither named nor planned yet.

### Headless mode

- Headless is an operating mode with a switch per API. It is off by default.
- Off: the website API cannot be reached from outside, and the server renders the pages directly.
- On: the released parts of the website API can be reached. Headless is not approved for production before the external test in [iteration 3](api_clients_f2v0i.md).

### Protection

Improve protection step by step along the [OWASP API Security Top 10](https://owasp.org/API-Security/), starting with what guests can reach: limits, spam protection for forms, allowed origins and protection against mass retrieval.

Carts and orders bring their definitions with their own crates, once those exist.

## Open

Review findings, recorded so they are not only in chat:

- Real customer accounts need a crate of their own, which is neither named nor planned yet.
- [The block definition](api_blocks_fb02j.md) still describes the headless switch as belonging to the block area, while this issue describes it per API.

## Done when

- `moox-test` publishes posts through a website definition. Drafts and admin fields never appear in it.
- With headless off, requests from outside are answered as if the API did not exist, while server-rendered pages keep working. Both states are tested.
- One resource in `moox-test` is tested with a field that is public, visible after login and off. Guests cannot find the hidden value through filters, sorting, search, the page source or the cache.
- A customer login is rejected by the admin API.
- A form can be submitted by guests and withstands spam and repeated requests.
- Every OWASP category is recorded as covered, open or not applicable. Unfixed vulnerabilities are not described in the public repository.
