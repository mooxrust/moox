---
id: iyosq
title: Describe forms, validation and writing in the admin definition
type: feature
status: active
priority: 2
scope: [moox/moox-api]
affects: [moox/moox-test, moox/moox-tenancy, repo/docs]
parent: ucdz9
blocked_by: [qil60]
assignee: alf_grok_moox-api_forms-iyosq
github:
---

# Describe forms, validation and writing in the admin definition

## Description

Step 2 of [Moox API V1](api_v1_ucdz9.md). Extend the admin definition with forms, and the API with create, update and delete.

- A form describes its fields, field types, sections, order, defaults, help texts and validation rules.
- This step adds the form slots to the UI specification: title, way back, field groups, save and cancel.
- Validation is defined once. The UI specification carries the rules a browser can check. The server always checks all of them.
- Rules that need server data, such as uniqueness, run only on the server.
- Writing accepts only fields that the definition marks as writable. Reading and writing are separate per field.

## Done when

- Posts and tags in `moox-test` can be created, updated and deleted through the definition.
- Validation errors are returned per field in one documented format that is part of the OpenAPI specification.
- Tests reject fields that are not writable, invalid values sent directly to the API, and writes to records of another tenant.
