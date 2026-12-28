---
id: uuk1m
title: Keep FetchPackages going when npm renames a package
type: bug
status: active
priority: 3
scope:
- datio/datio-source-npm
affects: []
parent: null
blocked_by: []
assignee: alf_claude_datio-source-npm_fix-rename-batch-crash
github: null
---

# Keep FetchPackages going when npm renames a package

## Description

When npm renames a package, the registry keeps answering 200 under the old URL, but the payload's name field is the new name (its _id stays the old one). Example: GET https://registry.npmjs.org/%400xn3va-org%2F0xn3va_package returns _id="@0xn3va-org/0xn3va_package" with name="@0xn3va-h1-org/0xn3va_package". store::save_package then returns "npm returned metadata for a different package", and the ? in jobs::FetchPackages::handle propagates the error out of the batch loop. The offending package stays details_pending, every FetchPackages run picks it up again as the lowest-id oldest-half candidate, and the entire batch keeps failing (14 consecutive failed jobs observed in the datio-worker queue). Documents already fetched after the bad one in the stream are discarded without being stored. Make the batch resilient: a per-package save failure must defer_details(&package) and record the error without aborting the loop, just like a fetch error already does. A renamed package is therefore deferred, the rest of the batch still saves its successful packuments, and the job ends with the usual aggregated failure.

## Done when

- store::save_package errors are handled inside the match in jobs::FetchPackages::handle the same way as fetch errors: the package is deferred with store::defer_details and the error is recorded in failure, without ? aborting the batch loop.
- A FetchPackages run that includes a package whose npm response carries a different name field finishes processing every other fetched packument instead of discarding them.
- A regression test in crates/datio-source-npm/tests/import.rs covers a FetchPackages batch where one packument reports a different name: the other packages are persisted and the batch returns a failure.
