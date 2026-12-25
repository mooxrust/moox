# Moox Core

Core crate for the Moox installer. Register `moox_core::CoreProvider` in the application `app.rs`. Crates extend the installer with their own steps. The crate is tenancy-capable and still runs without [`moox-tenancy`](../moox-tenancy/README.md).

## Installer

`moox:install` runs every registered [`InstallStep`](src/installer.rs) in priority order, then by name.

```sh
moox:install
moox:install --only=tenancy
moox:install --skip=tenancy
```

A crate adds a step after resolving `InstallerRegistry`:

```rust
registry.add(Arc::new(MyStep));
```

[`moox-tenancy`](../moox-tenancy/README.md) registers the tenancy step, including the first Super-Admin.
