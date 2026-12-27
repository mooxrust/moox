# Moox Packages

NPM frontend sources live here and stay in Git. Packages stay flat: `/packages/<name>`.

There are three frontend kinds:

| Kind | Role |
| --- | --- |
| admin | Domain UI of a crate. Usable in different shells. |
| website | Website islands and assets. |
| shell | Host that loads admin frontends. For now there is one web shell for Moox Web Admin. |

Vite+ runs inside each frontend package. A crate names the packages it uses; see [`crates/README.md`](../crates/README.md). `xtask` builds those packages and copies each package `dist/` into the consuming crate:

- `crates/<crate>/admin/dist`
- `crates/<crate>/website/dist`
- `crates/<crate>/shell/dist`

`node_modules` and those generated `dist` directories are gitignored.

Each named package needs `package.json` and a `build` script that writes `dist/`. The workspace pins Vite+ and its matching Vite core in `pnpm-workspace.yaml`. Run `pnpm install --frozen-lockfile` at the repository root. No global `vp` installation or Git hook is required.

- The three browser packages use `vp dev` and `vp build`. Keep the `/vendor/<package>/` base and the filenames `app.js` and `style.css` aligned with the consuming crate.
- The two source libraries expose TypeScript directly. Their `vp run --no-cache declarations` task uses TypeScript to emit only declarations into a clean `dist/`.
- Use `pnpm -r run build`, `pnpm -r run typecheck`, `pnpm -r run lint` and `pnpm -r run test` to check the frontend independently. Use `pnpm -r run format` to rewrite package sources. Generated route trees are excluded from formatting and linting.
- To work on one UI, use a command such as `pnpm --filter moox-jobs run dev`. The workspace commands in the [root README](../README.md#commands) continue to use package scripts.

[`moox-admin`](moox-admin/package.json) implements the admin components. [`moox-web`](moox-web/package.json) implements the web components with Basecoat and no React.

[`moox-webshell`](moox-webshell/package.json) is the admin host. It owns TanStack Router and the layout, and it loads the shared components from `moox-admin`. [`moox-test`](moox-test/package.json) is the admin package for the fullstack test crate. It generates a typed client from [`crates/moox-test/openapi.json`](../crates/moox-test/openapi.json) with `pnpm --filter moox-test run generate`. `just client-check` fails when that generated client is stale. The shell imports that package and Laravel serves the shell build.

[`datio-webshell`](datio-webshell/package.json) is the Datio Worker host. [`datio-worker`](datio-worker/package.json) is its admin package.

[`moox-jobs`](moox-jobs/package.json) is the standalone Jobs UI. The crate serves that build at `/jobs`.
