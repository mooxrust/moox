---
impact: major
---

Go reports module origin URLs to the shared repository order table. Without an origin, only GitHub, GitLab and Bitbucket module paths are reported. Consumers must register `RepositoriesProvider` with Go. Writes fail when the repositories schema is missing.
