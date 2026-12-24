---
impact: patch
---

A source is no longer reported as degraded because a single job failed. Health
now follows repeated failures: two failures in the same queue within fifteen
minutes, with the source's own leading run not successful since the later one.
Every failure stays readable in `last_error_at` as before, so nothing is lost
from the history.

Sources whose jobs are few and large show a real outage only with their second
failure, which may be considerably later; for those the failed jobs themselves
remain the faster signal.
