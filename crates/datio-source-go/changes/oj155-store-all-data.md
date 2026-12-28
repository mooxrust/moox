---
impact: minor
---

The daily Go vulnerability index is stored in `go_registry.vulnerabilities`; before, it was downloaded and discarded. Unknown fields of module index entries are kept in `versions.index_extra`, and a NUL byte no longer discards a `go.mod` file. Run the new migration before starting the new version.
