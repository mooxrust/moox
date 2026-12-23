# Moox Crates

Shared Rust crates live here and stay in Git. Generated apps depend on them through their [blueprints](../blueprints/README.md).

A crate names the frontend packages it uses. `xtask` builds those [packages](../packages/README.md) and writes the finished assets into the crate:

```toml
[package.metadata.moox]
rest = true
admin = "moox-core-admin"
website = "moox-core-website"
shell = "moox-webshell"
```

Unknown or missing keys are disabled. `rest` is a boolean. `admin`, `website` and `shell` name packages in `/packages`. The generated directories `admin/dist`, `website/dist` and `shell/dist` are gitignored.

[`moox-test`](moox-test/README.md) currently uses `admin = "moox-test"` and `shell = "moox-webshell"`.

[`moox-runtime`](moox-runtime/README.md) is the shared process entry for generated Laravel apps. It is not a UI module.
