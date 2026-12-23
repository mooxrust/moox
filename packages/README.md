# Moox Packages

NPM frontend sources live here and stay in Git. Packages stay flat: `/packages/<name>`.

There are three frontend kinds:

| Kind | Role |
| --- | --- |
| admin | Domain UI of a crate. Usable in different shells. |
| website | Website islands and assets. |
| shell | Host that loads admin frontends. For now there is one web shell for Moox Web Admin. |

Vite runs in the package, not in the crate. A crate names the packages it uses; see [`crates/README.md`](../crates/README.md). `xtask` builds those packages and copies each package `dist/` into the consuming crate:

- `crates/<crate>/admin/dist`
- `crates/<crate>/website/dist`
- `crates/<crate>/shell/dist`

`node_modules` and those generated `dist` directories are gitignored.

Each named package needs `package.json` and a `build` script that writes `dist/`. A package may also declare a `dev` script for Vite.

[`moox-webshell`](moox-webshell/package.json) is the admin host. It owns TanStack Router, the layout and the Base UI components. [`moox-test`](moox-test/package.json) is the admin package for the fullstack test crate. The shell imports that package and Laravel serves the shell build.

[`datio-webshell`](datio-webshell/package.json) is the Datio Worker host. [`datio-worker`](datio-worker/package.json) is its admin package.

[`moox-jobs`](moox-jobs/package.json) is the standalone Jobs UI. The crate serves that build at `/jobs`.
