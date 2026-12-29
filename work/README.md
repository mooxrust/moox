# Work

Issues live here as files. They are readable offline and versioned with the code. The binding rules for everyone are the [working agreements](../README.md#working-agreements). This file is the contract for the format.

[`STATUS.md`](../STATUS.md) is the index of open issues. It is generated and has no content of its own.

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
├── templates/issue.md                         # issue template
└── issues/
    ├── inbox/<topic>_<id>.md                  # scope not known yet
    └── <product>/<component>_<topic>_<id>.md
```

Products are `moox`, `datio`, `laraverse` and `alf`. `repo` holds work on the monorepo itself.

`<component>` drops the product prefix, so files sort by component: `moox-jobs` becomes `jobs_…`, `datio-worker` becomes `worker_…`. Use `app_…` when the component has the same name as its product, `all_…` for a whole product and `source_…` for `datio/datio-source-*`.

## Scope

A scope is `<product>/<component>`. The valid names are fixed in [`scopes.md`](scopes.md), including planned components. Do not invent scopes in an issue.

Crate, package and blueprint of the same name are one component. `moox/moox-jobs` covers `crates/moox-jobs` and `packages/moox-jobs`, `datio/*` covers every Datio component.

Issues declare two lists:

- `scope` is the area the work belongs to.
- `affects` lists further areas the work may change.

Reading is allowed everywhere. Changes outside both lists follow the [scope rule](../README.md#scope). `work/`, `STATUS.md` and `pnpm-lock.yaml` are shared and always allowed.

Store each issue under the product of its first scope. List additional affected components in `affects`.

### Checking changed paths

Run `just scope` after fetching. It compares the working tree with the merge base of HEAD and `origin/main`, including staged changes, unstaged changes and non-ignored untracked files. Moves check both paths. Set `MOOX_SCOPE_BASE` for another base revision. Pull request CI uses the first parent of the checked-out merge commit as `MOOX_SCOPE_BASE` and uses `MOOX_SCOPE_BRANCH` for the source branch on a detached checkout.

The check combines `scope` and `affects` from changed issue files assigned to that branch with status `active` or `done`. Issues already marked `done` at the merge base grant no scope, even if moved or edited. Keep new claims through review. Without a matching claim only shared paths pass. A parent issue grants no extra scope.

The component directory under `crates/`, `packages/` or `blueprints/` identifies its [registered scope](scopes.md). The same registry lists repository paths and allowed wildcards. Unknown and ambiguous paths fail. A passing result describes path coverage across the branch. It cannot verify approval, attribute individual lines to issues or detect changes to an interface used by untouched consumers.

## What to read

Start with [the index](../STATUS.md). Read the issue you are working on, its parent and relevant blockers. Check other issues whose `scope` or `affects` includes your component or a matching wildcard. Read their details when the work overlaps. Consult the component READMEs for current behavior.

### Branch overview

```sh
just issues
just issues 'datio/datio-source-*'
just context moox/moox-jobs
```

Both commands are read-only and use local Git data. Run `git fetch --all` separately to refresh remote-tracking refs. Only this worktree includes uncommitted edits. Other branches contribute their committed issue versions. Branch ages refer to tip commits. Identical tips share one source label.

The overview starts with this checkout and compares local and remote branches with `origin/main` (fallback: `main`, then HEAD). Base-only issues remain visible until merged. Older priority labels appear as `legacy:`. Branches contribute changes since their common ancestor. Exact issue blobs already in the base history are suppressed on other branches, including identical squash results. This comparison cannot prove that a branch was merged when the issue text changed.

Filters match `scope` and `affects`, including registered wildcards. Distinct active assignees for one ID produce a `CONFLICT` warning even when only one claim matches the filter. Follow the [claim protocol](#claim-an-issue) before taking work. `just context` also follows parents and blockers across scopes, including completed prerequisites. Use the source and issue path to inspect another version with `git show <ref>:<path>`.

## References

Use issue IDs in front matter. Store each relationship on the dependent issue.

- `parent` groups related work under one issue. It does not confer approval or impose an execution order.
- `blocked_by` lists prerequisites. Start work only when all listed issues are `done`.
- Missing IDs and cycles in either relationship are errors.

## Issues

Use the [issue template](templates/issue.md) for tasks and architecture decisions. For cross-component work, contract changes or decisions that are hard to reverse, record the alternatives, trade-offs, evidence and open questions in the issue. Distinguish proposals from approved decisions. Track separate implementation steps as child issues. Document shipped behavior in the component README.

| Status | Meaning | Set by |
| --- | --- | --- |
| `open` | Recorded, `scope` may be empty | Anyone, including agents |
| `ready` | Clear, scope is set, approved for work | A human |
| `active` | Claimed, set on the branch of the assignee | The assignee |
| `done` | Finished. Set on the branch before the pull request opens, effective with its merge | The assignee |
| `dropped` | Not planned, with the reason | A human |

- `type` is `bug`, `feature`, `task` or `docs`.
- `priority` follows the [priority definitions](#priorities).
- Issues without a scope go to `issues/inbox/`. They move to their product when they become `ready`.
- Finished issues stay until they are [removed separately](#removing-finished-issues).
- `github` stays empty. It is reserved for a later sync with GitHub.

The `id` has five random characters and starts with a letter. It never changes, even when the file is renamed. Create one with:

```sh
LC_ALL=C tr -dc 'a-z' </dev/urandom | head -c 1; LC_ALL=C tr -dc 'a-z0-9' </dev/urandom | head -c 4; echo
```

### Writing issues

Use the [assigned worktree](#local-agent-worktrees) on a published [working branch](#branch-names) whose tip matches `origin`. Confirm the [worker identity](#identity-registry) first. Pass the actual `user_worker` prefix explicitly. Keep `work/` and `STATUS.md` clean. Configure [signing](../README.md#commit-signing) and authenticate the GitHub CLI before publication.

These examples **commit and push immediately**. Substitute the assigned identity and actual issue details.

```sh
just issue-create alf_codex "Document queue retries" --type docs --priority 4 --scope moox/moox-jobs --description "Explain the retry policy." --done "The Jobs README includes a retry example."
just issue-claim a1234 alf_codex
```

Creation generates a five-character ID and starts at `open`. The defaults are `task`, P7 and the inbox. Repeat `--scope`, `--affects`, `--blocked-by` and `--done` as needed. Use `--parent <id>` for grouping. See `just issue-create --help` and `just issue-claim --help`.

Claiming requires a scoped, unassigned `ready` issue with completed blockers. Only use `--direct-request` for an explicit maintainer instruction to implement an `open` issue. It does not set `ready`. Neither command creates a branch or grants human approval.

Both commands refresh refs, check other worktrees and branches, validate the index and sign a commit limited to the issue and index. After pushing, they recheck claims and request signature verification through `gh` for standard GitHub HTTPS and SSH remotes. A conflict requires a maintainer decision even if the push succeeded. Never begin implementation after a failed check. Inspect `git status` and the published tip before retrying. A signing failure can leave staged files, a rejected push leaves a local commit, and a post-publication failure leaves the remote commit in place.

### Removing finished issues

Remove finished issues in a separate change, never in the pull request that closes them. `just scope` reads the claim from the issue file, and a squash merge would otherwise drop the text from the history of `main`.

```sh
git fetch origin
just issue-prune --dry-run
just issue-prune
```

The command deletes an issue when `origin/main` records exactly this text as `done` and no other file mentions its ID. Mentions in issues removed by the same run do not count. It lists the files that still refer to the others. Update those references first if they are obsolete. To preserve historical context, link to the file at a specific commit without keeping the ID elsewhere. The command does not remove `dropped` issues and does not commit. It cannot see references on other branches. `just work-check` reports missing `parent` and `blocked_by` issues after a merge.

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

**Priority storage:** Use an integer from `1` through `7` in issue front matter. The status index shows the corresponding P1–P7 labels. Issues closed before migration retain their historical numeric values.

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

### Start work

Do this at the start of every session that changes the repository, before claiming anything:

1. Check and remove your own old worktrees. Pass your confirmed [worker identity](#identity-registry):

   ```sh
   git fetch --all --prune
   just worktree-prune alf_codex --dry-run
   just worktree-prune alf_codex
   ```

   The command removes a worktree and its local branch only when it is clean and a merged pull request has its exact commit. It prints why it keeps the others. Finish, publish or report those. It never touches worktrees of other workers. Stop your processes in a worktree first. It also keeps worktrees with ignored local data. Inspect `.env`, `data/` and `storage/` of the generated apps yourself, then pass `--discard-apps`.
2. [See unmerged work](#see-unmerged-work) and base new work on the fetched `origin/main`, not on the state of the local checkout.
3. Create your [worktree](#local-agent-worktrees) before the first change. This includes documentation and issues.
4. Run `just deps` there and report failures and new Laravel releases, see [dependency checks](../README.md#dependency-checks).

### Claim an issue

1. Check unmerged work, the issue's ID and status, its scope and dependencies. Respect existing claims and working trees.
2. Create a working branch using the convention above from the verified, agreed base (normally `main`). Publish it immediately. This makes work visible, not approved for integration.
3. Set `status: active` and `assignee` to the actual published branch name. Commit and push the claim before writing code. Check other published claims for the same issue ID again after pushing.
4. If there is a competing claim, stop and report it to a maintainer. Do not choose a winner or delete the other branch. The new branch naming convention no longer provides the atomic same-name protection of `issue/<id>`; a pushed claim and explicit conflict check are necessary.
5. Do the work. The claim itself does not change the index. Publish work and blockers promptly. Set `status: done` in the last commit before opening the pull request, then run `just status` and `just work-check`. Until the merge, the open pull request shows that the work is in review. Record CI results and later evidence there. The issue stays `done` while you address findings on the branch.
6. Push and [open the pull request](#pull-request-review) without asking.
7. [After the merge](#after-the-merge), the responsible worker updates the running platforms and removes its worktree and branch. Only a human releases someone else's claim. To give up your own claim, publish the handoff and release your claim in accordance with the maintainer's instructions.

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

### Local agent worktrees

Follow the [parallel work agreement](../README.md#parallel-work). After discovery, use `git worktree list` and `git branch -vv` to check the path and branch. Resume only a worktree assigned to your session. If the branch is already checked out elsewhere, resolve ownership before continuing. Never force a second checkout.

For a new branch, set `branch` to the [worker branch name](#branch-names) and `base` to the verified base commit. From the repository root, create a sibling worktree as part of the [claim procedure](#claim-an-issue).

```sh
git worktree add -b "$branch" "../$branch" "$base"
cd "../$branch"
git push -u origin "$branch"
```

Publish the claim and check for competing claims before implementation. Run edits and checks from the assigned worktree. Keep generated apps, local environment files and dependencies there. For a fresh development environment, use `just setup` only after checking the [app settings](../blueprints/README.md). Worktrees share host services. Reserve distinct ports, domains and databases or use an isolated runtime before generating apps, migrating or running checks that use those resources. Check command defaults for shared database targets.

After merge, stop your processes and inspect `git status --short --branch` and any ignored local data worth keeping. Preserve unpublished commits, changes and local data. From outside the clean worktree, run `git worktree remove "<path>"` for your own finished worktree before deleting its branch. If removal fails, investigate without forcing it. Leave other sessions and their claims intact. [`just worktree-prune`](#start-work) performs these checks.

`just issue-create` and `just issue-claim` refuse the primary checkout. Pass `--remote-checkout` only in a disposable remote environment, where no maintainer uses the checkout.

### After the merge

Merged code does not reach a running worker on its own. The process keeps its old binary until it is rebuilt and restarted. The worker responsible for the pull request does this on the machine that runs the platform. Without access to it, name the affected apps and the open steps in the pull request.

1. Update the primary checkout. Continue only if it is clean and on `main`. Otherwise report it to the maintainer and do not switch branches or discard anything.

   ```sh
   git status --short --branch
   git pull --ff-only
   ```

2. Find the affected apps. The summary of the pull request's CI run lists them under `Generated apps`. If none is running on this machine, continue with step 6.
3. Generate and build each affected app, then run its migrations if the pull request contains any. `just migrate` changes the database in the app's `.env`, which can be a live one.

   ```sh
   just generate datio-worker
   just build datio-worker
   just migrate datio-worker
   ```

4. Restart the queue worker and the scheduler. A restart costs every running job one try, so wait for long jobs. For the launchd agents on macOS:

   ```sh
   launchctl kickstart -k "gui/$(id -u)/com.moox.jobs.datio-worker"
   launchctl kickstart -k "gui/$(id -u)/com.moox.schedule.datio-worker"
   ```

   Changed queues or concurrency also need a new unit, see [supervision modes](../crates/moox-jobs/README.md#supervision-modes). Restart `just dev`, `just queue-worker` and `just scheduler` processes where they were started.
5. Verify that the processes started after the build and that `/jobs` shows a current worker heartbeat and no new failures.
6. Remove your worktree and branch as in [start work](#start-work), and record the result in the pull request.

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

Open the pull request as soon as the assigned work is finished, checked and pushed. Do not ask for permission. An approved issue or a direct maintainer request covers it. Ask only if the work is incomplete, a required check fails or the scope has changed. Never merge without the human decision below.

#### Issue link

Link the issue at the full commit SHA that sets it to `done`:

```sh
echo "https://github.com/mooxrust/moox/blob/$(git rev-parse HEAD)/$(git ls-files 'work/issues/*_a1234.md')"
```

A link to a branch breaks when the branch is deleted, a link to `main` when the issue is [removed](#removing-finished-issues). GitHub keeps the commits of a pull request. For work without an issue, write `- Work item: no issue, <reason>`. The [pull request workflow](../.github/workflows/pull-request.yml) checks this.

Keep the PR short and evidence-based. Use the [GitHub PR template](../.github/pull_request_template.md) for the scope, work item (or direct maintainer request), worker, summary, component-specific release impact, breaking changes, release-note fragment links or recorded gaps, and check status. Agents creating a PR through an API must fill the same fields rather than assume GitHub prefilled them. The work item remains the scope and assignment record.

1. **Implementation:** The assigned worker performs the relevant checks and records commands, outcomes, and any unverified or unavailable checks in the PR. CI provides visible automated evidence when available ([CI contract](../README.md#pull-request-ci)); passing CI is not a review.
2. **Independent review:** Another worker checks the exact PR head commit against the work item, scope, compatibility, tests, docs and the [verified signatures of every introduced commit](../README.md#commit-signing). Record a terse GitHub PR review or comment: `Worker`, `Commit`, `Result` (`pass`, `changes-requested`, `not-run`, or `n/a`), and evidence or blocking findings. Herd is preferred for real runtime and browser checks; use any worker with the actual required environment. A docs-only PR may have no runtime/browser check; mark it `n/a` with the reason. Do not claim a pass for a check that was not run. The reviewer does not change the branch. The assignee fixes findings. Review findings belong in the PR, not only in chat. Review must be refreshed when the reviewed changes are modified.
3. **Human decision:** A human must approve the actual PR and its limitations before integration. The merge follows that approval and closes the issue. Use the native GitHub approving review from a separate eligible account where possible. If the implementer and human share the PR author's account and formal self-approval is unavailable, the responsible human must explicitly record the decision in the PR conversation; an AI must not fabricate or submit a human approval. Unresolved blockers or failed checks stop integration. If a necessary check is unavailable, only a human can expressly accept the documented limitation; it never becomes a passing check. Approval is bound to the reviewed PR head, its effective changes against the target base, and the intended merge method, not to the SHA of a future squash commit. Before integration, confirm that the approved head has not changed and re-check the effective changes and applicable checks against the current base; if the head or reviewed changes differ, refresh review and human approval. A squash merge may produce a new GitHub-signed commit with a different SHA; it must contain exactly the approved changes, preserve required signatures and linear history, and its resulting SHA and signature must be verified and recorded. Prefer squash merging when permitted; do not use rebase merging if it would invalidate signatures or use an administrator bypass for unsigned commits. Do not treat approval of a work item's scope as approval to merge or publish a release.

The reviewer, runtime tester and human do not need to be assigned by the harness name; select them based on capability and independent identity. Keep the PR check status (`pass`, `fail`, `pending`, `not-run`, `n/a`) and review result separate from the human decision (`pending`, `approved`, `changes-requested`).

### Signing handoff

For an existing unsigned proposal or a maintainer-authorized handoff, the independent reviewer may combine review and signing: after reviewing the exact original head, create a **new, separately named and published worker branch** from the agreed verified base (not from the unsigned head). Materialize the reviewed changes as one new signed commit, retaining the original proposal and its review evidence. Avoid rewriting the original worker branch, taking ownership of its claim without maintainer authorization, or importing unsigned ancestors.

Record the original worker, original and replacement commit IDs, and review result, with a link to the original PR. Use a valid `Co-authored-by: Name <email>` trailer only for an authorized and verified co-author identity; record the actual worker label separately. Add `Reviewed-by: Amp` (or the actual reviewer identity) only after that worker really performed and passed the independent review. A trailer is an attribution, not proof of signing, review or human approval.

Compare the reviewed and replacement trees (for an unchanged base, `git diff --exit-code <reviewed-head> <signed-head>`); if the base or content has changed, compare the effective changes and review the differences. Verify all new commits, rerun applicable checks, and record the results against the new head in a replacement PR linked to the original. The responsible human must approve that PR before integration. Keep the original PR until the handoff and disposition are agreed. Never bypass signature protection through an administrator merge.

This is a non-destructive fallback, not an exemption from the commit-signing agreement. Normal work still creates verified commits whenever possible.
