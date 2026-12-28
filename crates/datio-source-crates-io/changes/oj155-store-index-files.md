---
impact: minor
---

Fetched sparse index files are stored whole in `crates_io.index_files`, including `pubtime`, `features2` and unknown fields. NUL bytes in API responses no longer prevent a crate from being stored. Run the new migration before starting the new version.
