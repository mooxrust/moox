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
- `priority` is `1` to `4` or `backlog`, see [below](#priorities).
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
| `1` | Breaks local development, or a bug to fix first. Empty means generate, rebuild, build, packages, crates and apps work |
| `2` | Current workflow. Useful, not an outage |
| `3` | Product work: frontends, further crates, the first real project |
| `4` | Installation and public exposure. Not ready, and not safe yet |
| `backlog` | Named later work, below priority 4 |

Start at priority 1. Priority 4 and backlog do not describe a broken local setup.

### Claim an issue

The branch `issue/<id>` is the claim. A second attempt fails, in the same clone when the branch is created and between machines when it is pushed.

1. Check unmerged work, see below.
2. Create `issue/<id>` from `main`.
3. Set `status: active` and `assignee`, commit and push before writing code. If the push is rejected, someone else was faster.
4. Do the work. Set `status: done` in the last commit and run `just status`. The claim itself does not change the index.
5. After the merge, delete the branch. To give up a claim, delete it as well.

The commit in step 3 is required. Two branches on the same commit would both be pushed successfully. Only a human releases the claim of someone else. Two machines without network notice a double claim only when they push.

If an environment prescribes another branch name, put that name in `assignee` and push the claim commit there. Git does not prevent a double claim in that case, so check unmerged work again after pushing.

### See unmerged work

Commit new issues and claims at once and push them as soon as possible. Everyone else can then list changes that are not on `main` yet:

```sh
git fetch --prune
git log --all --not origin/main --source --name-status --format='%h %S %an, %ar: %s' -- work/
```
