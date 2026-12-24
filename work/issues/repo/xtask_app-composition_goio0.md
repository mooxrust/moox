---
id: goio0
title: Compose features per app
type: feature
status: open
priority: 3
scope: [repo/xtask]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Compose features per app

## Description

There is no generic way to select features per app. Each blueprint lists its providers in `app.rs`, and Cargo metadata is the feature graph of the workspace, so another member can select extra modules.

## Done when

- A blueprint declares its features, and exactly those are built and registered.
