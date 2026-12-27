---
id: vu3ee
title: Strip NUL bytes from npm packuments before writing them to Postgres
type: bug
status: active
priority: 3
scope:
- datio/datio-source-npm
affects: []
parent: null
blocked_by: []
assignee: alf_claude_datio-source-npm_strip-nul-bytes
github: null
---

# Strip NUL bytes from npm packuments before writing them to Postgres

## Description

Postgres rejects the NUL character (U+0000) in TEXT columns and the \u0000 escape in JSONB, but some npm packuments carry it inside readmes, descriptions or deep in version metadata (e.g. a UTF-16-encoded readme in idm-reservation-search-results-details-lib). save_package therefore fails the UPDATE on npm_registry.packages for the whole FetchPackages batch, piling up many identical failures in Moox Jobs and leaving the affected packages with details_pending stuck at true. Sanitise strings, arrays and object keys recursively in every value that save_package, save_page and save_downloads send to the database, so a single bad packument no longer takes a batch down.

## Done when

- The strip_nuls helper removes '\0' from Value::String, Value::Array, Value::Object values and keys recursively, and strip_nuls_from_string handles standalone TEXT fields.
- save_package applies the helper to description, latest, maintainers, document and time before the UPDATE, and as_json sanitises everything it serialises.
- save_downloads sanitises the downloads_raw object before persisting it.
- A FetchPackages batch that includes a packument with NUL bytes (e.g. idm-reservation-search-results-details-lib) finishes successfully and clears details_pending for the affected packages.
- Unit tests in crates/datio-source-npm/src/store.rs cover strip_nuls, strip_nuls_from_string and as_json for the sanitisation path.
