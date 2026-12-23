# Moox Apps

This directory is generated and gitignored. Only this README is tracked.

Blueprints in `/blueprints` describe each app. `xtask` creates the Laravel Rust skeleton with the current framework version, applies the blueprint, and writes the local workspace lockfile.

```sh
just generate
just generate moox
just rebuild
just rebuild moox
just build moox
```

`generate` creates missing apps and refreshes blueprint overlays. `rebuild` removes the generated skeleton and creates it again. Both keep durable runtime files such as `.env`, `data/`, `live/`, `storage/` and `.runtime/`.

Do not edit generated app trees as the source of truth. Change the blueprint or a crate, then generate again.
