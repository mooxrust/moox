---
title: Work structure in the monorepo
summary: Milestones, plans and issues as files under work/, with tooling, the split of STATUS.md and a later GitHub sync.
status: accepted
scope: [repo/docs, repo/xtask]
affects: []
milestone:
depends_on: []
owner: adrolli
github:
---

# Work structure in the monorepo

## Summary

Milestones, plans and issues live as files under `work/`. Everything works locally and without GitHub. A scope on every plan keeps agents inside their area and limits what they have to read.

The format is defined in [`work/README.md`](../../README.md), the binding rules in the [working agreements](../../../README.md#working-agreements). This plan holds the reasoning and the steps that are still missing: tooling, the split of `STATUS.md` and the sync with GitHub.

## Current state

- Concepts lived outside the repository, where other developers and agents could not find them.
- `STATUS.md` mixes open work, workflow notes, warnings and a description of what exists. Every agent reads all of it, and every change touches the same file.
- Several agents work at the same time, more developers will join. Much of the work happens locally and not on GitHub.

## Solution

### Files instead of GitHub Issues

Files are readable offline and versioned with the code. The price is that a file on a branch is missing on `main`. Reading all branches, not only `main`, makes up for it.

One file per issue avoids conflicts. In a test, three branches with different issues merged cleanly, while a shared list conflicted with two.

### The plan is the epic

An epic groups work by topic, a milestone by result and date. A plan already groups its issues, so a separate epic would duplicate it. GitHub has milestones as an object and represents epics as issues with sub-issues.

### Scope

The scope of a file follows from its directory name. The valid scopes, including planned components, are fixed in [`work/scopes.md`](../../scopes.md), so a typo or an invented name is an error. Together they assign every tracked file to exactly one scope or to the shared files.

It is a guardrail, not a ban. Some work has to cross components: the commit "Moox Jobs init" touched 16 scopes, because Jobs was wired into every blueprint. Such work is declared in `affects` beforehand.

### The branch is the claim

All agents currently act through the same GitHub account, so an assignee alone does not tell them apart. Git rejects the second `issue/<id>` branch, which needs no additional service.

## Steps

1. **Rules and format.** `work/`, templates, working agreements and the first three plans.
2. **Split `STATUS.md`.** Every entry becomes an issue, moves to the README of its component or is dropped. The mapping is reviewed before the change. This waits until no other work edits the file.
3. **`STATUS.md` becomes an index** of issues and plans without content of its own. "In place" and the warnings move to the READMEs. Proposal: generate it from `work/`, because a list maintained by hand goes stale and causes merge conflicts.
4. **Tooling in `xtask`:**

   | Command | Purpose |
   | --- | --- |
   | `just issues [scope]` | Overview of `main` and all branches, with branch and age |
   | `just context <scope>` | The plans to read for a scope, in full or as a summary |
   | `just scope` | Compare a branch with `main` and fail on undeclared scopes |
   | `just work-check` | Validate front matter, scopes, ids, references and cycles |

   Creating and claiming issues gets commands as well. Names may change during implementation.
5. **CI** runs `just scope` and `just work-check` once the repository has CI.
6. **GitHub sync.** It needs its own accepted plan. The outline below only makes sure the format allows it.

## GitHub sync, outline

Files on `main` lead, GitHub is a mirror.

| File | GitHub |
| --- | --- |
| Issue | Issue |
| Plan | Issue with summary and link to the file, acts as the epic |
| Milestone | Milestone with due date |
| `id` | Invisible marker in the text |
| `github` | Number on GitHub, empty until the first sync |
| `open`, `ready`, `active` | Open, with a label |
| `done`, `dropped` | Closed as completed or not planned |
| `type`, `priority`, `scope` | Labels |
| `parent`, otherwise `plan` | Sub-issue of it |
| `blocked_by` | Dependency |

The marker also stores the Git checksum of the last synced file. The sync can read that version from Git and see which side changed since:

| Changed since the last sync | Result |
| --- | --- |
| Only the file | GitHub is updated |
| Only GitHub | Pull request that changes the file |
| Both | The file wins, the GitHub version becomes a proposal in a pull request |

- Issues from outside are not turned into files automatically. Anyone can write on GitHub, and agents treat files as instructions. A human takes them over one by one.
- Comments stay on GitHub. Results are written into the file.
- GitHub allows at most 100 sub-issues per issue and eight levels.

## Evidence

Checked with plain Git and a small script outside the repository.

| Statement | State |
| --- | --- |
| Every tracked file belongs to exactly one scope or is shared | Verified in the repository |
| Comparing changed paths with the scope detects foreign areas | Tested on two real commits |
| A second claim fails, in the same clone and on push | Tested |
| Changes on unmerged branches can be listed, locally and after a push | Tested |
| An issue can move out of the inbox while it is edited elsewhere | Tested |
| An older file version can be read through its checksum | Tested |
| `just context` selects the right plans | Assumed |
| Cloud agents may push `issue/<id>` branches | Open, their branch is often prescribed |
| GitHub sync | Outline only |

## Risks

| Risk | Precaution |
| --- | --- |
| Approvals are a rule, not a technical lock. Agents could set `ready`, `accepted` or `affects` themselves | A separate GitHub account for agents and required reviews once a second developer joins. Authors cannot approve their own pull requests, so required reviews would block the only maintainer today |
| The scope check compares paths, not meaning. A changed interface inside `moox-jobs` that Datio uses goes unnoticed | Tests, and reading summaries of the components the code depends on |
| Merged branches still look unmerged after a squash merge | Delete branches after merging |
| Two machines without network claim the same issue | It shows on push; files cannot prevent it |

## Decisions

### Decided

- Milestones, plans and issues are files under `work/`. Public visibility is fine.
- A plan is the epic. Plans are grouped by product.
- Plans name their scope, agents report changes outside it. Scopes come from a fixed list.
- Files, issues and milestones are written in English.
- `STATUS.md` becomes an index of issues and plans without content of its own.
- A GitHub sync through the API is a later goal.

### Proposed

- Generating `STATUS.md` instead of maintaining it by hand.
- The conflict rules of the GitHub sync.

### Open

- Whether cloud agents may push `issue/<id>` branches.

## Sources

- [GitHub: sub-issues](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-sub-issues), [milestones](https://docs.github.com/en/issues/using-labels-and-milestones-to-track-work/about-milestones) and [issue dependencies](https://docs.github.com/en/rest/issues/issue-dependencies)
- [GitHub: approving pull requests](https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/approving-a-pull-request-with-required-reviews)
