---
impact: major
---

Move posts and tags from `/api/posts` and `/api/tags` to `/api/admin/v1/test/`. Clients must sign in as Admin or Super-Admin. The posts list formats published timestamps. Database-per-tenant mode keeps each tenant's posts in that tenant database.
