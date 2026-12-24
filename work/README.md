# Work

Milestones, plans and issues live here as files. They are readable offline and versioned with the code. The binding rules for everyone are the [working agreements](../README.md#working-agreements). This file is the contract for the format.

[`STATUS.md`](../STATUS.md) is the index of open issues, plans and milestones. It is generated and has no content of its own.

```sh
just status      # write STATUS.md
just work-check  # validate work/ and check that STATUS.md is up to date
```

Run both after every change in `work/` and commit the index with it. When a merge conflicts in `STATUS.md`, run `just status` instead of resolving it by hand.

## Layout

```text
work/
├── README.md
├── scopes.md                                  # fixed list of scopes
├── templates/                                 # copy these
├── milestones/<product>_<topic>.md
├── plans/<product>/<component>_<topic>.md
└── issues/
    ├── inbox/<topic>_<id>.md                  # scope not known yet
    └── <product>/<component>_<topic>_<id>.md
```

Products are `moox`, `datio`, `laraverse` and `alf`. `repo` holds work on the monorepo itself.

`<component>` drops the product prefix, so files sort by component: `moox-jobs` becomes `jobs_…`, `datio-worker` becomes `worker_…`. Use `app_…` when the component has the same name as its product, `all_…` for a whole product and `source_…` for `datio/datio-source-*`.

| Object | Question | Size |
| --- | --- | --- |
| Milestone | Which result, by when? | May span several plans and products |
| Plan | What do we build, and why this way? | One topic with a fixed scope |
| Issue | What is to be done? | One branch, one merge |
| Sub-issue | Part of an issue | Only when an issue is too large |

A plan is our epic. There is no separate epic object.

Small, clear tasks need no plan. Write one for work that touches several components, changes a contract or is hard to undo.

## Scope

A scope is `<product>/<component>`. The valid names are fixed in [`scopes.md`](scopes.md), including planned components. Do not invent scopes in a plan or issue.

Crate, package and blueprint of the same name are one component. `moox/moox-jobs` covers `crates/moox-jobs` and `packages/moox-jobs`, `datio/*` covers every Datio component.

Plans and issues declare two lists:

- `scope` is the area the work belongs to.
- `affects` lists further areas the work may change.

Reading is allowed everywhere. Changes outside both lists follow the [scope rule](../README.md#scope). `work/`, `STATUS.md` and `pnpm-lock.yaml` are shared and always allowed.

A plan is stored under the product of its first scope. Other products go into `affects`, never into a second copy.

## What to read

Do not read every plan. For a given scope:

| Plans | Read |
| --- | --- |
| The plan you work on and those in its `depends_on` | Full text |
| Other plans whose `scope` or `affects` contains your scope or its product wildcard | Front matter with `summary` |
| Plans of components your code depends on | `summary` |
| Everything else, and plans that are `implemented`, `rejected` or `superseded` | Nothing |

Open a full plan only when its summary is relevant to the task. To list every summary:

```sh
grep -rE '^(status|scope|affects|summary):' work/plans
```

## References

A reference is stored once, on the dependent side. The reverse direction is searched, not written down.

| Field | In | Points to | Example |
| --- | --- | --- | --- |
| `milestone` | Plan, issue | One milestone | `moox_admin` |
| `plan` | Issue | One plan | `moox/admin_themes` |
| `parent` | Sub-issue | One issue | `k7f3q` |
| `blocked_by` | Issue | Issues | `[m2x8d]` |
| `depends_on` | Plan | Plans | `[moox/admin_themes]` |

- Milestones and plans are referenced by path without `.md`, issues by `id` only.
- Without its own value, an issue inherits `milestone` and `plan` from its parent, then `milestone` from its plan.
- An issue starts when everything in `blocked_by` is `done`. A plan becomes `accepted` when everything in `depends_on` is `accepted` or `implemented`.
- Dangling references and cycles are errors. When renaming a plan or milestone, update its references in the same change.

## Milestones

Template: [`templates/milestone.md`](templates/milestone.md). Status is `open` or `closed`, `due` is optional. The body states the goal and when it is reached. Do not list plans or issues in it.

## Plans

Template: [`templates/plan.md`](templates/plan.md). `summary` is one sentence that lets a reader decide whether the plan matters to them.

| Status | Meaning | Code allowed |
| --- | --- | --- |
| `draft` | In progress, may be on `main` | No, only experiments outside `main` |
| `accepted` | Approved by a maintainer | Yes |
| `implemented` | Done, the READMEs are the contract now | Only through new issues |
| `rejected` | Dropped, with the reason | No |
| `superseded` | Replaced, with a link to the successor | No |

A plan separates what is decided, proposed and open, and what is verified, tested or assumed. Implementation steps are issues that reference the plan.

When a plan is implemented, its lasting part moves into the README of the component. The plan stays as the reasoning behind it. A plan is never the operating contract.

## Issues

Template: [`templates/issue.md`](templates/issue.md).

| Status | Meaning | Set by |
| --- | --- | --- |
| `open` | Recorded, `scope` may be empty | Anyone, including agents |
| `ready` | Clear, scope is set, approved for work | A human |
| `active` | Claimed, set on the branch of the assignee | The assignee |
| `done` | Finished | The same merge as the code |
| `dropped` | Not planned, with the reason | A human |

- `type` is `bug`, `feature`, `task` or `docs`.
- `priority` follows the [priorities and temporary storage compatibility rules](#priorities).
- Issues without a scope go to `issues/inbox/`. They move to their product when they become `ready`.
- Finished issues stay in place, so references keep working.
- `github` stays empty. It is reserved for a later sync with GitHub.

The `id` has five random characters and starts with a letter. It never changes, even when the file is renamed. Create one with:

```sh
LC_ALL=C tr -dc 'a-z' </dev/urandom | head -c 1; LC_ALL=C tr -dc 'a-z0-9' </dev/urandom | head -c 4; echo
```

### Priorities

| Priority | Meaning |
| --- | --- |
| P1 — Critical | The factory is broken, there is a security issue, or a product is broken. |
| P2 — Blocker | A show blocker prevents further development or delivery. |
| P3 — Major bug | A confirmed bug requires urgent resolution. |
| P4 — Important | A minor bug or an important feature. |
| P5 — Enhancement | A non-essential feature or improvement. |
| P6 — Backlog / waiting | Deferred work or work waiting for a dependency. |
| P7 — Unknown | Not yet assessed or classified. |

Start at P1, subject to readiness, dependencies, scope and existing claims. P7 is for triage, not a normal implementation priority.

**Storage transition:** These are the agreed priority definitions. The current issue front matter, template and `just status` / `just work-check` tooling still accept the legacy values `1` to `4` and `backlog`. The current generated index therefore has legacy priority labels, not verified P1–P7 classifications. Do not treat existing values as automatically reclassified, insert unsupported values or edit `STATUS.md` by hand. The next tooling change must migrate the validator, generator and template to numeric `1` through `7`, reassess the open issues (not mechanically renumber them), and regenerate and validate the index. Until then, keep compatible front matter and explicitly state the new classification for newly assessed work in its description. A local worker must validate the migration with `just status` and `just work-check`.

### Identity registry

The human aliases below are the maintainers' agreed mapping to GitHub accounts. An authenticated GitHub login can identify the authorized account (case-insensitive); it is not proof of who is physically using it, which user is responsible for a shared-account session, or which AI harness is executing an action. Multiple workers can operate through the same account.

| User prefix | GitHub login |
| --- | --- |
| `alf` | `adrolli` |
| `sam` | `wp1111` |
| `jessy` | `jbagsik` |
| `kim` | `Kim-the-Diamond` |
| `aziz` | `AzGasim` |
| `reinhold` | `Reinhold-Jesse` |

A worker identity consists of the responsible user prefix and actual worker label, for example `alf_chatgpt`. Establish it once per session from a maintainer-confirmed assignment, approved harness configuration, or existing verified claim owned by that session; a dedicated account may identify the user prefix if it agrees with the known assignment. Use the actual harness and execution environment; never infer the worker from the GitHub login. For shared accounts or bots, use the confirmed session assignment and record the account separately. Ask the maintainer only when the assignment is missing, ambiguous or conflicts with available evidence; do not ask again for every action when the assignment remains valid. If concurrent instances of one user/worker pair need distinction, use a unique kebab-case worker suffix (for example `alf_chatgpt-2`) while keeping four underscore-separated branch parts. Only a human approves registry changes. Do not confuse an AI action authorized through a human's account with action or approval by the human.

### Branch names

New working branches use four underscore-separated parts:

```text
<user>_<worker>_<product>_<details>
```

Use a stable user and worker identity, the product or component being changed (for monorepo work, `repo`), and a short, descriptive kebab-case suffix. Examples:

```text
alf_claude_moox-jobs_fix-ui-bugs
kim_herd_datio-core_add-sync-contract
jessy_grok_moox-theme_basic-implementation
aziz_codex_moox-admin_add-navigation
reinhold_chatgpt_moox-blocks_concept
sam_cursor_moox-theme_style-asset-generator
```

Cursor and Grok refer to the same worker setup in this factory: Cursor is the harness and Grok is its model. Both labels occur in branch names; they do not represent two separate harnesses or capabilities. ChatGPT and Codex are distinct worker types. Do not infer ownership of an issue from the branch name alone.

### Claim an issue

1. Check unmerged work, the issue's ID and status, its scope and dependencies. Respect existing claims and working trees.
2. Create a working branch using the convention above from the verified, agreed base (normally `main`). Publish it immediately. This makes work visible, not approved for integration.
3. Set `status: active` and `assignee` to the actual published branch name. Commit and push the claim before writing code. Check other published claims for the same issue ID again after pushing.
4. If there is a competing claim, stop and report it to a maintainer. Do not choose a winner or delete the other branch. The new branch naming convention no longer provides the atomic same-name protection of `issue/<id>`; a pushed claim and explicit conflict check are necessary.
5. Do the work. Set `status: done` in the last commit and run `just status` and `just work-check`. The claim itself does not change the index. Publish work and blockers promptly.
6. After the merge, the responsible worker deletes its finished branch. Only a human releases someone else's claim. To give up your own claim, publish the handoff and release your claim in accordance with the maintainer's instructions.

Existing `issue/<id>` branches and their claims remain valid until finished or released; do not rename, steal or duplicate them during this transition. Where the harness mandates another branch name, record that actual name and explain the exception. If a worker cannot publish or inspect claims, report the limitation and do not start implementation on an assumed exclusive claim.

### See unmerged work

Before taking work, establish the state of the available checkout:

```sh
git status --short --branch
git worktree list
git fetch --all
git branch -vv
git log --all --oneline -20
git log --all --not origin/main --source --name-status --format='%h %S %an, %ar: %s' -- work/
```

Fetching updates remote-tracking references; it does not integrate work into the current branch. Inspect other relevant branch heads, work items, commits and diffs before changing the same scope. Do not automatically pull, merge, rebase, reset or stash to make states look identical. In a GitHub-only environment, inspect the available remote branches, commits and work files instead and state that local-only work and uncommitted files are invisible. Commit new issues and claims immediately and publish them as soon as possible. `STATUS.md` is an index of the checked-out state, not the live state of every worker.

### Worker coordination

The registry below describes the current factory configuration and preferred tasks, not exclusive assignments. Verify capabilities in the actual session. A local designation does not guarantee that each session can read local files or access the browser.

| Harness / worker family | Execution setup | Preferred work |
| --- | --- | --- |
| Claude | Remote | Complex implementation, refactoring, architecture |
| Herd | Local | Runtime checks, browser and UI checks, integration testing |
| Cursor (Grok model) | Local | IDE-oriented development, focused changes, frontend implementation |
| Codex | Local | Implementation, repository-wide changes, tests and technical analysis |
| ChatGPT | Local workflow | Product concepts, architecture reviews, UX, documentation and cross-component analysis |
| Amp | Remote | Implementation and technical checks; verify the available orb runtime and tooling in each session |

The branch examples identify possible user/worker combinations, not a list of active assignments. Record verified worker identity, harness/model when known, local or remote execution, repository, runtime and browser access, and available capabilities when claiming or handing off work. Never publish host details, credentials or other sensitive information. Keep long-lived capability descriptions here; record actual assignments on the issue and its published branch rather than maintaining a second live registry. Communicate scope, blockers, dependencies, current evidence and the next step in the same issue, branch or pull request so that another worker can resume from repository evidence.

Git history describes changes and their reasons. Use the [versioning and release contract](../README.md#versioning-and-releases) for changelogs and release notes. Preferred capabilities above guide assignments but are not exclusive roles or evidence of actual access.

### Pull request review

Keep the PR short and evidence-based. Use the [GitHub PR template](../.github/pull_request_template.md) for the scope, work item (or direct maintainer request), worker, summary, component-specific release impact, breaking changes, release-note fragment links or recorded gaps, and check status. Agents creating a PR through an API must fill the same fields rather than assume GitHub prefilled them. The work item remains the scope and assignment record.

1. **Implementation:** The assigned worker performs the relevant checks and records commands, outcomes, and any unverified or unavailable checks in the PR. CI provides visible automated evidence when available ([CI issue](issues/repo/all_ci_y2q33.md)); passing CI is not a review.
2. **Independent review:** Another worker checks the exact PR head commit against the work item, scope, compatibility, tests, docs and the [verified signatures of every introduced commit](../README.md#commit-signing). Record a terse GitHub PR review or comment: `Worker`, `Commit`, `Result` (`pass`, `changes-requested`, `not-run`, or `n/a`), and evidence or blocking findings. Herd is preferred for real runtime and browser checks; use any worker with the actual required environment. A docs-only PR may have no runtime/browser check; mark it `n/a` with the reason. Do not claim a pass for a check that was not run. Review findings belong in the PR, not only in chat. Review must be refreshed when the reviewed changes are modified.
3. **Human decision:** A human must approve the actual PR and its limitations before integration. Use the native GitHub approving review from a separate eligible account where possible. If the implementer and human share the PR author's account and formal self-approval is unavailable, the responsible human must explicitly record the decision in the PR conversation; an AI must not fabricate or submit a human approval. Unresolved blockers or failed checks stop integration. If a necessary check is unavailable, only a human can expressly accept the documented limitation; it never becomes a passing check. Approval is bound to the reviewed PR head, its effective changes against the target base, and the intended merge method, not to the SHA of a future squash commit. Before integration, confirm that the approved head has not changed and re-check the effective changes and applicable checks against the current base; if the head or reviewed changes differ, refresh review and human approval. A squash merge may produce a new GitHub-signed commit with a different SHA; it must contain exactly the approved changes, preserve required signatures and linear history, and its resulting SHA and signature must be verified and recorded. Prefer squash merging when permitted; do not use rebase merging if it would invalidate signatures or use an administrator bypass for unsigned commits. Do not treat approval of a work item's scope as approval to merge or publish a release.

The reviewer, runtime tester and human do not need to be assigned by the harness name; select them based on capability and independent identity. Keep the PR check status (`pass`, `fail`, `pending`, `not-run`, `n/a`) and review result separate from the human decision (`pending`, `approved`, `changes-requested`).

### Signing handoff

For an existing unsigned proposal or a maintainer-authorized handoff, the independent reviewer may combine review and signing: after reviewing the exact original head, create a **new, separately named and published worker branch** from the agreed verified base (not from the unsigned head). Materialize the reviewed changes as one new signed commit, retaining the original proposal and its review evidence. Avoid rewriting the original worker branch, taking ownership of its claim without maintainer authorization, or importing unsigned ancestors.

Record the original worker, original and replacement commit IDs, and review result, with a link to the original PR. Use a valid `Co-authored-by: Name <email>` trailer only for an authorized and verified co-author identity; record the actual worker label separately. Add `Reviewed-by: Amp` (or the actual reviewer identity) only after that worker really performed and passed the independent review. A trailer is an attribution, not proof of signing, review or human approval.

Compare the reviewed and replacement trees (for an unchanged base, `git diff --exit-code <reviewed-head> <signed-head>`); if the base or content has changed, compare the effective changes and review the differences. Verify all new commits, rerun applicable checks, and record the results against the new head in a replacement PR linked to the original. The responsible human must approve that PR before integration. Keep the original PR until the handoff and disposition are agreed. Never bypass signature protection through an administrator merge.

This is a non-destructive fallback, not an exemption from the commit-signing agreement. Normal work still creates verified commits whenever possible.
