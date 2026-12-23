# Moox Crates

Shared Rust crates live here and stay in Git. Generated apps depend on them through their blueprints.

A crate names the frontend packages it uses. `xtask` builds those packages and writes the finished assets into the crate:

```toml
[package.metadata.moox]
rest = true
admin = "moox-core-admin"
website = "moox-core-website"
shell = "moox-webshell"
```

`moox-test` currently uses `admin = "moox-test"`.

The generated directories `admin/dist`, `website/dist` and `shell/dist` are gitignored.

`moox-runtime` is the shared process entry for generated Laravel apps. It implements `--moox-validate`, writes `MOOX_READY_FILE` after boot, loads production `runtime.env`, and sets `APP_BASE_PATH` from `MOOX_RELEASE_DIR` when needed.

`moox-test` is the first crate for the fullstack test run.
