---
impact: major
---

Packagist reports stored package repository URLs to the shared repository order table. Consumers must register `RepositoriesProvider` with Packagist. Writes fail when the repositories schema is missing.
