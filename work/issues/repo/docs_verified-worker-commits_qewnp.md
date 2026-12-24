---
id: qewnp
title: Enable verified commits for ChatGPT workers
type: task
status: open
priority: 4
scope: [repo/docs]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Enable verified commits for ChatGPT workers

## Description

Priority assessment: P4 (important improvement); the numeric front matter remains compatible with the current priority tooling. CI and licensing remain higher priorities.

ChatGPT must be able to publish reviewable changes without requiring an additional worker solely to sign each commit. Prefer native GitHub capabilities over a new service. The active `protect_main` ruleset requires verified signatures and linear history on `main`. On 2026-12-24, PR #8 at `2f5afebe` was blocked: both introduced commits (`50eab90d`, `2f5afebe`) were unsigned. Existing REST contents API commits from PR #6 were also unsigned. Squash merging in the GitHub UI is not a reliable workaround: GitHub can reject the unsigned head commits during its mergeability check even if the final squash commit would be signed. Rebase merge does not preserve verified signatures. See [rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets#require-signed-commits) and [signature verification](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification).

### Investigate simpler options first

- Check whether the installed ChatGPT GitHub integration adds support for GitHub GraphQL [createCommitOnBranch](https://docs.github.com/en/graphql/reference/commits#createcommitonbranch), including automatic signing where supported and an expected head OID to avoid overwriting concurrent work. The currently exposed REST commit/contents methods do not provide this signing path.
- Evaluate GitHub's signed web-editor commits after an authorized browser login; test whether the actual environment can create verified commits reliably, including practical multi-file changes. Do not equate browser access with a permanent credential or promise an untested workflow.
- Where direct authenticated Git access is available, prefer authorized per-harness SSH/GPG signing or a supported GitHub signing mechanism. Do not transfer or expose keys or tokens.
- Verify each candidate on an explicitly authorized worker test branch and read the complete commit signature result. Do not weaken rules, bypass branch protection, or create additional unsigned commits merely to test an already disproven path.

### Interim review and signing handoff

For an existing unsigned proposal or a maintainer-authorized handoff, the independent reviewer may combine review and signing: after reviewing the exact original head, create a **new, separately named and published worker branch** from the agreed verified base (not from the unsigned head). Materialize the reviewed changes as one new signed commit, retaining the original proposal and its review evidence. Avoid rewriting the original worker branch, taking ownership of its claim without maintainer authorization, or importing unsigned ancestors.

Record the original worker, original and replacement commit IDs, and review result, with a link to the original PR. Use a valid `Co-authored-by: Name <email>` trailer only for an authorized and verified co-author identity; record the actual worker label separately. Add `Reviewed-by: Amp` (or the actual reviewer identity) only after that worker really performed and passed the independent review. A trailer is an attribution, not proof of signing, review or human approval.

Compare the reviewed and replacement trees (for an unchanged base, `git diff --exit-code <reviewed-head> <signed-head>`); if the base or content has changed, compare the effective changes and review the differences. Verify all new commits, rerun applicable checks, and record the results against the new head in a replacement PR linked to the original. The responsible human must approve that PR before integration. Keep the original PR until the handoff and disposition are agreed. Never bypass signature protection through an administrator merge.

This is a non-destructive fallback, not an exemption from the commit-signing agreement. Normal work still creates verified commits whenever possible.

### Out of scope

Do not build a signing relay, change branch protection, edit `.github/`, deploy a credential-bearing service or introduce a new scope in this issue. If native approaches prove insufficient, present an explicitly scoped follow-up proposal for a GitHub App-based relay (including trigger authorization, credential custody, payload limits, restricted file writes, CI triggering and security review); implementation requires separate maintainer approval. CI and licensing take precedence.

## Done when

- At least one supported native signing path is demonstrated on an authorized worker branch with GitHub reporting `verified: true`, or each investigated option has a documented reproducible blocker.
- The simplest workable path is documented in the shared working agreements, including actual identity, capability limitations, concurrency protection and review/approval requirements.
- The interim separately signed review handoff is documented and validated without altering another worker's branch or bypassing signature protection.
- No signing relay or workflow changes have been introduced by this issue.
