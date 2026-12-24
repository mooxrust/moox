---
id: qil60
title: Register the REST routes of crates automatically
type: feature
status: open
priority: 3
scope: []
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Register the REST routes of crates automatically

## Description

Crates register their REST routes by hand. The `rest` key in `[package.metadata.moox]` is only a flag. The component is not decided. Shared REST behaviour belongs in Moox, not in a Datio crate.

## Done when

- The component is decided and added to the scopes if necessary.
- An enabled crate exposes its REST routes without code in the blueprint beyond its provider.
