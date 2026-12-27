---
impact: minor
---

Add the Admin mark on tenant users and admit Admin and Super-Admin to the admin API. The `users.admin` column is added by a new migration. Signed-in sessions are bound to the host that created them. After deploy, a signed-in session without a stored host is ended once so login and logout remain possible.
