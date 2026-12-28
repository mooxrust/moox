---
impact: minor
---

GitHub fetches no longer stop at repositories that cannot be stored, NUL bytes are removed, and repositories are refreshed every 30 days. The owner account ID and type are stored as columns, taken from the same response. Consumers must run the new migration. A short rate limit wait no longer ends a longer pause.
