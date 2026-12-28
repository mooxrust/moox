---
impact: major
---

crates.io reports stored crate repository URLs to the shared repository order table, including after a dump import. Consumers must register `RepositoriesProvider` with crates.io. Writes fail when the repositories schema is missing.
