---
impact: patch
---

Keep `FetchPackages` running when npm answers with a different name than requested, which happens when a package is renamed while the old URL still responds. The affected package is deferred like a fetch error, the rest of the batch is stored, and the job reports the aggregated failure instead of discarding every packument fetched after the renamed one.
