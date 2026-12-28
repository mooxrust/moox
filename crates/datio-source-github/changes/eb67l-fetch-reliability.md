---
impact: patch
---

GitHub fetches no longer stop at repositories that cannot be stored, NUL bytes are removed, and repositories are refreshed every 30 days. The stored payload keeps repository fields only and drops owner, organization and parent objects. A short rate limit wait no longer ends a longer pause.
