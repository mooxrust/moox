# moox-test

Throwaway crate for the first fullstack test run. The folder is `moox-test`; the Cargo package is `moox-test-crate` so it does not collide with the generated app. It exposes `GET /api/status`, paginated `GET /api/posts` and `GET /api/tags`, and serves the [`moox-webshell`](../../packages/moox-webshell/package.json) host from `shell/dist`. The shell loads the [`moox-test`](../../packages/moox-test/package.json) admin package.

Posts and tags live in this crate, including migrations and factories. The crate is tenancy-capable: it registers `posts`, `tags` and `post_tag`, and writes `tenant_id` from the current tenant. Without a tenant, `slug` stays unique. With a tenant, uniqueness is per `tenant_id`, so two tenants may share a slug. The matching app blueprint is [`blueprints/moox-test`](../../blueprints/moox-test/README.md). After migrate, seed the generated app so the admin lists have rows. Client routes such as `/posts` return the same shell HTML.
