---
id: hhj9g
title: Package and install apps outside the monorepo
type: feature
status: open
priority: 4
scope: [repo/xtask]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Package and install apps outside the monorepo

## Description

`just build` compiles release binaries. Packaging and installation outside the development workspace are not implemented. An installed app must not depend on the monorepo, `just` or `xtask`.

## Done when

- An app can be installed and updated on a machine without the repository.
- Worker and scheduler run there with OS-native units.
