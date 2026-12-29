---
impact: patch
---

Jobs control requests require a session and its CSRF token. Clients without a session, such as curl scripts, now get 403 on `POST /api/jobs/*`. Generated apps no longer allow any browser origin to call `/api` paths, including routes of other crates such as `/api/sources`, `/api/status` and `/api/tenancy`, so another site cannot read their responses or complete a cross-origin preflight. Regenerate apps to rewrite `src/config/cors.rs`.
