# Moox Apps

This directory is generated and gitignored. Only this README is tracked.

Blueprints in `/blueprints` describe each app. `xtask` creates the Laravel Rust skeleton with the current framework version, applies the blueprint, writes `herd.yml` from the blueprint `APP_URL`, and writes the local workspace lockfile.

```sh
just generate
just generate <app>
just generate moox

just rebuild
just rebuild <app>
just rebuild moox

just build
just build <app>
just build moox
```

`generate` creates missing apps and refreshes blueprint overlays. `rebuild` removes the generated skeleton and creates it again. `build` compiles the selected apps and stages a release candidate. Without a target, each command uses `all`. Both generate and rebuild keep durable runtime files such as `.env`, `data/`, `live/`, `storage/` and `.runtime/`.

Do not edit generated app trees as the source of truth. Change the blueprint or a crate, then generate again.
