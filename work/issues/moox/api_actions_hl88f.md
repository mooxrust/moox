---
id: hl88f
title: Add actions, reactive components and TOML overrides
type: feature
status: open
priority: 2
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, repo/docs]
parent: ucdz9
blocked_by: [g8bmf]
assignee:
github:
---

# Add actions, reactive components and TOML overrides

## Description

Step 4 of [Moox API V1](api_v1_ucdz9.md). Complete the admin definition.

### Actions

- Resource actions, form actions and table actions, including bulk actions.
- An action describes its label, placement, confirmation and optional input form. The server decides whether it is allowed for each record.
- A bulk action applies to the selected records, sent as a list with an upper limit. The response names the result for each record.

### Reactive components

- Simple conditions, such as showing a field depending on another, are data in the UI specification.
- Everything else is computed on the server: the form sends its state by REST and receives the new state.
- Live updates are not part of this step. They follow with the [shared SSE layer](admin_shared-sse_vjjq1.md).
- Webhooks are not used here. They connect servers and belong to [external clients](api_clients_f2v0i.md).

### TOML overrides

- A customer can override the definition in a TOML file that is read at runtime, without a rebuild.
- The TOML may change presentation, and it may restrict fields, filters and actions. It cannot unlock permanently locked fields, remove required validation or grant access.
- What the TOML forbids is no longer available to the later settings in the UI.
- An invalid file or an unknown name stops the start with a clear message.

## Open

- Location of the file, and whether a change needs a restart. Proposal: one `moox.toml` for the installation next to the `.env`, read at the start, so a change needs a restart. Settings per tenant follow with the [configurator](api_clients_f2v0i.md).
- Review finding: that location is still a proposal. Step 4 of V1 cannot treat it as decided.

## Done when

- `moox-test` has one action of each kind, one condition in the browser and one reactive field computed on the server.
- Overrides change the UI specification, the OpenAPI specification and the behaviour of the server alike.
- Tests reject actions that are not allowed, including single records within a bulk action, and every attempt to loosen the definition through the TOML.
