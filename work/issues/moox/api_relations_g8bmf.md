---
id: g8bmf
title: Support relations and relation managers in the admin definition
type: feature
status: open
priority: 2
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, repo/docs]
parent: ucdz9
blocked_by: [iyosq]
assignee:
github:
---

# Support relations and relation managers in the admin definition

## Description

Step 3 of [Moox API V1](api_v1_ucdz9.md). Extend the admin definition with relations at two levels.

- **Simple relations:** a relation as a table column, filter or form field, including searchable options.
- **Relation managers:** a table of related records on the detail or edit page, with its own columns, form and actions such as attach and detach.

This step adds the slots for details and relations to the UI specification. Included relations use the query language from [step 1](api_contract_qil60.md), limited to what the definition allows and to a fixed depth.

A related record is protected by its own resource. A relation never gives access to records or fields that the user could not reach directly.

## Done when

- Posts and tags in `moox-test` can be linked through a form field and through a relation manager.
- Lists with relations avoid one query per row, and a test proves it.
- Tests reject includes that are not allowed or too deep.
- Tests reject attaching records of another tenant, and reading locked fields through a relation or its options.
