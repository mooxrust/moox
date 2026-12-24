# Moox Apps

This directory is generated and gitignored. Only this README is tracked.

Blueprints in [`/blueprints`](../blueprints/README.md) describe each app. `xtask` creates the Laravel Rust skeleton with the current framework version, applies the blueprint, writes `herd.yml` from the blueprint `APP_URL`, and writes the local workspace lockfile.

```sh
just generate
just generate <app>
just rebuild
just rebuild <app>
just build
just build <app>
```

`generate` creates missing apps and refreshes blueprint overlays. `rebuild` removes the generated skeleton and creates it again. `build` compiles the selected apps and stages a release candidate. Without a target, each command uses `all`. Both generate and rebuild keep durable runtime files such as `.env`, `data/`, `live/`, `storage/` and `.runtime/`. An existing `.env` keeps its current values. Generate adds only keys that are missing from the blueprint `env.example`.

`build`, `validate`, `dev` and `run` generate a missing app first. After a blueprint change, run `just generate <app>` before relying on the generated tree. The command index is in the [root README](../README.md#commands).

Do not edit generated app trees as the source of truth. Change the blueprint or a crate, then generate again.
