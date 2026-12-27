---
impact: patch
---

Strip NUL (`\u0000`) bytes from strings, arrays and object keys in every value npm packuments send to Postgres, so a single packument with `\u0000` in a readme or description no longer fails the UPDATE on `npm_registry.packages` and takes an entire FetchPackages batch down.
