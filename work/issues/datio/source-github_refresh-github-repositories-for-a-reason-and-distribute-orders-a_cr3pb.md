---
id: cr3pb
title: Refresh GitHub repositories for a reason and distribute orders across workers
type: feature
status: open
priority: 4
scope:
- datio/datio-source-github
- datio/datio-source-repositories
affects:
- datio/datio-worker
- datio/datio-core
parent: tw2gi
blocked_by: []
assignee: null
github: null
---

# Refresh GitHub repositories for a reason and distribute orders across workers

## Description

The GitHub source cannot finish its work today. Every order becomes due again 30 days after any result, whether or not anything changed. The maintainer asked on 2026-12-29 for clear reasons that make a repository due again, and for this issue to plan how orders are distributed across several workers, possibly with several GitHub accounts and servers.

### Current state

Measured on the live worker on 2026-12-29:

- About 1.23 million `github.com` orders have never been fetched. About 28,000 repositories are stored. The harvest of Go and npm is still running and added roughly 60,000 orders per hour.
- `GITHUB_ORDERS_PER_JOB=30` allows 1,800 requests per hour, about 1.3 million in 30 days. Refreshing every repository every 30 days would use the whole budget and leave nothing for new ones.
- The authenticated REST limit is 5,000 requests per hour, 3.6 million in 30 days.
- Of the 28,163 stored repositories, 9 % had a push in the last 30 days, 34 % in the last year, and 49 % had none for three years. 6 % are archived. Laravel packages were fetched first, so this sample is not representative of all orders.

### Part 1: reasons to fetch

An order is due only when at least one reason applies. The reason is stored with the order, so the dashboard can show why work exists. Proposal, to be confirmed before implementation:

| Reason | Signal | Order |
| --- | --- | --- |
| `requested` | A consumer such as Laraverse asks for current data | First |
| `new` | The repository has never been fetched | Second, ecosystem priority as today |
| `released` | A registry source reports a new version after the last fetch | Third |
| `active` | The last answer shows a recent push, or the repository passes a popularity threshold | After all new orders, at an interval that grows with inactivity |
| `retry` | The last attempt failed without a final result | Backoff as today |
| `recheck` | Skipped (404), archived or long inactive | Rarely, only with spare budget |

Age alone is not a reason. Open points:

- The intervals and thresholds for `active` and `recheck`, derived from a measured budget.
- How a source reports a new version. Today `report` does not distinguish a release from a repeated harvest, and a repeated report must not make an order due.
- Stars and forks change without a release. Decide how old these values may become for each class.
- Whether public events, for example the hourly GH Archive files, can serve as a change signal without spending the API budget.

### Part 2: more results per request

Evaluate before adding accounts, because it may remove the need for them:

- Use the unused part of the REST limit.
- GraphQL can query several repositories in one request. Measure the real cost, the time limit and the error behavior for batches. Compare the fields with the REST answer, because the [storage rule](../../../crates/datio-core/README.md#stored-data) requires keeping everything received.
- Conditional REST requests with `ETag`. GitHub documents that an authorized request answered with 304 does not count against the primary limit. This helps refreshes, not first fetches.
- The budget is shared with the `package.json` fetches in [s3f7r](source-github_fetch-package-json-from-github-for-non-npm-packages_s3f7r.md).

### Part 3: distribution across workers

- `take_due` already reserves orders with `FOR UPDATE SKIP LOCKED` and a time-limited reservation. Workers on one shared database therefore take different orders. Plan what changes for workers with their own database or server.
- `github.sync_state` holds one pause for the whole source. With several credentials, the limit, remaining budget and pause belong to a credential, so that one exhausted account does not stop the others.
- Each worker uses only its own credential from its own environment. Tokens are never stored in the shared database, in orders or in logs.
- A lost worker releases its orders when the reservation ends. A late or duplicate result must not damage newer data.
- Record which worker fetched an order. The dashboard shows throughput and remaining budget per worker.
- Adding or removing a worker needs no code change and no manual split of orders.

### Condition for several accounts

Checked on 2026-12-29, not legal advice. The [GitHub Terms of Service](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service) allow one person or legal entity one free account plus one free machine account, and forbid sharing API tokens to exceed the rate limits. More servers with the same account do not raise the limit, because it applies per user.

Creating accounts only to multiply the limit therefore risks suspension. Before any second account is used, a maintainer decides which setup is permitted, for example a GitHub App, a paid plan with a higher limit, accounts of different responsible people, or a written answer from GitHub. The distribution must also work with a single account.

## Done when

- A maintainer has confirmed the reasons, their order, and the intervals and thresholds.
- An order becomes due only for a stored reason. The general 30-day refresh is gone.
- First fetches cannot be displaced by refreshes, except for `requested`.
- The cost of GraphQL batches and conditional requests is measured, and the choice is recorded with its reasons.
- A maintainer has recorded which account setup is permitted before more than one account is used.
- Several workers process orders without fetching the same order twice, and limits and pauses apply per credential.
- Tests cover due reasons, a lost worker, a late result and one exhausted credential among several.
- The dashboard shows open orders by reason and a realistic remaining time for first fetches.
- The READMEs of both sources and of Datio Worker describe the resulting behavior.
