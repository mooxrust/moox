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

[`moox-components`](moox-components/README.md) defines the first component set, the shared variables and the optional alignment contract.

[`moox-admin`](moox-admin/README.md) uses `admin = "moox-admin"` and delivers the admin UI. [`moox-web`](moox-web/README.md) uses `website = "moox-web"` and delivers the web UI.

[`moox-test`](moox-test/README.md) currently uses `admin = "moox-test"` and `shell = "moox-webshell"`. The shell loads the shared admin components once from `moox-admin`.

[`datio-core`](datio-core/README.md) uses `admin = "datio-worker"` and `shell = "datio-webshell"`. The source crates [`datio-source-packagist`](datio-source-packagist/README.md), [`datio-source-crates-io`](datio-source-crates-io/README.md), [`datio-source-go`](datio-source-go/README.md) and [`datio-source-npm`](datio-source-npm/README.md) keep schema and jobs. [`datio-sync`](datio-sync/README.md) derives source modes from data.

Datio Core owns the common identity, source-definition and observation contracts.
Source crates depend on Core and register their own metadata and collectors, never
the reverse. Core's HTTP API reads only persisted observations; source schemas are
queried by source-owned background collectors.

[`moox-core`](moox-core/README.md) owns the installer. [`moox-tenancy`](moox-tenancy/README.md) owns tenant identity and isolation. [`moox-api`](moox-api/README.md) owns the admin API contract. Moox crates are tenancy-capable and still run without that crate. Datio crates are not tenancy-capable. [`moox-jobs`](moox-jobs/README.md) is the core queue crate. It uses `admin = "moox-jobs"` and serves the standalone UI at `/jobs`. [`moox-schedule`](moox-schedule/README.md) writes the OS-native scheduler units. Their contracts live in those READMEs.
