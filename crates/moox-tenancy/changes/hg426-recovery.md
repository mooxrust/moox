---
impact: minor
---

Keep failed tenant provisioning from dropping a pre-existing database, resume interrupted setup only for an empty database, and keep serving closed until the tenancy installer finishes. Database-per-tenant mode uses `moox_tenancy_central` as the default connection so migrate, refresh and install target the central database.
