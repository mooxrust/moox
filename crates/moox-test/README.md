# moox-test

Throwaway crate for the first fullstack test run. The folder is `moox-test`; the Cargo package is `moox-test-crate` so it does not collide with the generated app. It exposes `GET /api/status`, serves posts and tags through [`moox-api`](../moox-api/README.md) at `/api/admin/v1/test/posts` and `/api/admin/v1/test/tags`, and serves the [`moox-webshell`](../../packages/moox-webshell/package.json) host from `shell/dist`. The shell loads the [`moox-test`](../../packages/moox-test/package.json) admin package.

The admin API requires a session. An Admin of the current tenant is admitted. A Super-Admin is admitted while impersonating a tenant user on that tenant host. Guests and other signed-in users are rejected. The old `/api/posts` and `/api/tags` routes are gone.

Posts and tags live in this crate, including migrations and factories. The crate is tenancy-capable: it registers `posts`, `tags` and `post_tag` during provider `register`, writes `tenant_id` from the current tenant, and lets `post_tag.tenant_id` default from the current RLS setting. Without a tenant, `slug` stays unique. With a tenant, uniqueness is per `tenant_id`, so two tenants may share a slug. The matching app blueprint is [`blueprints/moox-test`](../../blueprints/moox-test/README.md). After migrate, seed the generated app so the admin lists have rows. The local seeder also creates tenant `demo` and Admin `admin@demo.moox-test.test`. Client routes such as `/posts` return the same shell HTML.

The committed OpenAPI file is [`openapi.json`](openapi.json). The admin package generates its typed client from that file. `just client-check` fails when the generated client is stale. A Super-Admin on the central host cannot list or show tenant posts and tags.
