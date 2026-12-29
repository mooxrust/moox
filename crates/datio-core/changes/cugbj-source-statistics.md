---
impact: major
---

The dashboard shows packages, estimated records and size of every source, calculated once per hour in the background. `GET /api/sources` returns them as `statistics`.

`SourceDriver` has the new required field `statistics`. Each source declares its database schema and label, for example `Statistics::packages("npm_registry", "Packages")`. Run the new migration before starting the new version. `laravel datio:statistics:refresh` calculates the first values without waiting for the hourly run.
