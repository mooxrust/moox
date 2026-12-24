---
id: nbz3a
title: Decide how much of the Go manifest history Datio keeps
type: task
status: open
priority: 7
scope: [datio/datio-source-go]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Decide how much of the Go manifest history Datio keeps

## Description

The Go index lists 67.8 million versions, and every one of them needs two
requests for its `go.mod` and its `.info`. That is about 136 million requests,
roughly eighty days at the current pace, and the pace is already a choice of
this installation rather than a proxy limit ([Pace](../../../crates/datio-source-go/README.md#pace)).
Bandwidth is not the problem: a `.mod` and an `.info` together average 305
bytes, so the whole history is only about 21 GB.

Open question: does Datio need a manifest for every indexed version, or only
for the most recent ones per module? The answer decides whether the backfill is
a multi-week run that finishes or a permanent trickle.

## Done when

- A decision is recorded, with the reason, in the source README.
- If the history is limited, the job selects accordingly and the progress goal
  reflects the chosen scope instead of all indexed versions.
