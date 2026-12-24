---
id: zfnzz
title: Automate component releases and changelogs
type: feature
status: open
priority: 2
scope: [repo/xtask]
affects: [repo/docs]
milestone:
plan:
parent:
blocked_by: [y2q33]
assignee:
github:
---

# Automate component releases and changelogs

## Description

New priority assessment: P4 (important feature); the front matter uses the compatible legacy value until the priority-tooling migration.

Implement the `just release <component> <patch|minor|major|stable>` entry point from the [versioning and release contract](../../../README.md#versioning-and-releases). A merge is not a release. Use the component-local `changes/` fragments and merged PR evidence to prepare versioned component changelogs and aggregate platform release notes without maintaining a second manual log. The `stable` action explicitly proposes `1.0.0` from `0.x` after a human has decided that the public contract is stable; it is not a PR impact value. Work out the exact release-tag and artifact convention before publishing.

The [CI issue](all_ci_y2q33.md) is a prerequisite and supplies automated checks; [packaging and installation](xtask_packaging_hhj9g.md) and [licensing](all_license_v9mas.md) must be considered before actual distribution. This issue is open for planning and approval; it does not authorize publication or changes to product versions.

## Done when

- The command selects a named component, reads its versions and existing release state, validates the requested SemVer release action, and presents an exact proposed version and tag without modifying or publishing an existing release. The `stable` action requires an explicit human stability decision, selects exactly `1.0.0` from `0.x`, and rejects use on already stable components.
- The preparation step checks the selected commit, working tree, component dependencies, release-impact evidence, required CI and release artifacts. It fails clearly on incompatible or incomplete evidence and records unverified checks.
- The component changelog and release notes are generated from the reviewed per-change fragments, reconciling gaps against merged PR evidence; breaking changes include migration guidance. Consume only fragments included in the approved release change and retain future fragments. Missing notes do not block ordinary integration but must be reconciled before release. Composed platforms identify the exact component versions.
- The release plan shows the intended version, commit, tag, artifact destinations and checks. Publication is a separate, explicitly human-approved action. It cannot overwrite an existing version or silently publish on a failed or unavailable check.
- Tests cover version transitions including 0.x, explicit stabilization to 1.0.0 and invalid stabilization requests, unchanged components, breaking changes, fragment discovery and consumption, missing evidence, dry runs, repeated invocations and interrupted releases. Document the command in the root README once implemented.
