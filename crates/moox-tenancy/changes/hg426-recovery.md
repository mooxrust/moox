---
impact: minor
---

Keep failed tenant provisioning from dropping a pre-existing database, resume or delete interrupted setup only when the leftover database has no user objects, types, large objects or extra extensions, recover an incomplete provision after a crash, restore the caller context when tenant entry fails, and keep serving closed until the tenancy installer finishes. Database-per-tenant mode uses `moox_tenancy_central` as the default connection so migrate, refresh and install target the central database.
