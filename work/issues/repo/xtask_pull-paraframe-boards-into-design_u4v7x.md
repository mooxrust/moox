---
id: u4v7x
title: Pull Paraframe boards into design
type: feature
status: done
priority: 4
scope:
- repo/xtask
affects:
- repo/docs
parent: null
blocked_by: []
assignee: alf_claude_repo_design-pull
github: null
---

# Pull Paraframe boards into design

## Description

The admin UI is designed in Paraframe. Issues and other workers need a versioned state of these screens without copying links by hand. Paraframe serves boards through a local HTTP API while the app is open. A command mirrors the configured boards one way into `design/<board>/`. Paraframe stays the source. A handwritten README per board records which screens are binding, because boards also hold variants and drafts.

## Done when

- `just design-pull` writes the board index, the design guide of a named style and one HTML file per screen for every board in `design/boards.toml`. A second run without changes leaves the files untouched.
- Renamed and deleted screens are followed by their stable ID. Handwritten files are never changed.
- Screens without a status in the board README are reported. A closed or unreachable Paraframe fails without changing files.
- `design/` belongs to a registered scope and its rules are documented.
