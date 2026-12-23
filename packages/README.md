# Moox Packages

NPM frontend sources live here and stay in Git. Packages stay flat: `/packages/<name>`.

There are three frontend kinds:

| Kind | Role |
| --- | --- |
| admin | Domain UI of a crate. Usable in different shells. |
| website | Website islands and assets. |
| shell | Host that loads admin frontends. For now there is one web shell for Moox Web Admin. |

Vite runs in the package, not in the crate. `xtask` builds the named packages and copies each package `dist/` into the consuming crate:

- `crates/<crate>/admin/dist`
- `crates/<crate>/website/dist`
- `crates/<crate>/shell/dist`

`node_modules` and those generated `dist` directories are gitignored.

A crate names the packages it uses:

```toml
[package.metadata.moox]
rest = true
admin = "moox-core-admin"
website = "moox-core-website"
shell = "moox-webshell"
```

Each named package needs `package.json` and a `build` script that writes `dist/`. A package may also declare a `dev` script for Vite.

`moox-test` is the first package for the fullstack test run.
