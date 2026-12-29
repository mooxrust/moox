---
impact: patch
---

Jobs control requests require the session CSRF token. Generated apps no longer allow any browser origin to call `/api` paths, so another site cannot read Jobs responses or complete a cross-origin preflight.
