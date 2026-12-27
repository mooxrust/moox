---
impact: minor
---

Laravel Rust 0.6 throttles login to five attempts per minute per login and client network. A throttled JSON client receives `429` instead of `422`. The counter is not tenant-aware: failed attempts for an email on one tenant also throttle that email on other tenants and the central host for clients in the same network.
