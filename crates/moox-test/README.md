# moox-test

Throwaway crate for the first fullstack test run. The folder is `moox-test`; the Cargo package is `moox-test-crate` so it does not collide with the generated app. It exposes `GET /api/status` and serves the [`moox-webshell`](../../packages/moox-webshell/package.json) host from `shell/dist`. The shell loads the [`moox-test`](../../packages/moox-test/package.json) admin package.

The matching app blueprint is [`blueprints/moox-test`](../../blueprints/moox-test/README.md). Client routes such as `/about` return the same shell HTML.
