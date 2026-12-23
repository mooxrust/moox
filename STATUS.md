# Status

This file is the tracked gap list for Moox Rust. Keep it current whenever a gap is closed or a new one appears. The operating contract stays in [`README.md`](README.md).

## In place

- Fresh clone loads the Cargo workspace. `apps/` tracks only `apps/README.md`.
- `xtask` generates apps from blueprints, builds candidates, validates and deploys.
- `herd.yml` is generated from the blueprint `APP_URL` and stays out of Git.
- [`moox-runtime`](crates/moox-runtime/README.md) implements `--moox-validate`, readiness and `APP_BASE_PATH`.
- [`moox-test`](crates/moox-test/README.md) is the first fullstack slice: crate REST, MiniJinja page, React package.

## Open gaps

### Product

- Product crates `moox-core`, `moox-ai` and `moox-hub` do not exist.
- Generated apps other than `moox-test` are Laravel Rust skeletons.
- Shared admin shell, Vite composition host, automatic REST registration, MiniJinja website cache, prewarming, islands and SSE are missing.
- The Moox AI harness is missing. Build, validate and deploy are still a manual `just` workflow.

### Build and generate

- `just build` creates a missing app. It does not refresh an existing app after a blueprint edit. Run `just generate <app>` after blueprint changes. `just dev` does not watch `blueprints/`.
- The source fingerprint uses `git ls-files`. Generated apps and the local `Cargo.lock` are gitignored, so edits to a generated `app.rs` or to resolved crate versions do not invalidate build or validation.
- Validation boots the candidate and checks `public/` and `resources/views`. Module registration, assets and crate-specific smoke tests are not part of the current runtime check.

### Frontends

- Generated Laravel apps keep Inertia, npm and `package-lock.json`. Crate UIs live in `packages/*` with pnpm.
- `just check`, `just test` and `just lint` cover the Cargo workspace and `packages/*`. They do not cover the generated app frontends.
- [`packages/moox-test`](packages/moox-test/package.json) declares `build`, `dev` and `typecheck`. It has no `lint`, `test` or `format` scripts, so those gates skip it.

### Platform

- Per-app feature or platform-specific composition is not implemented.
- Windows self-deployment is not supported.
- There is no CI, no root license file.

## Maintenance

When work closes a gap, remove or rewrite the matching entry in the same change. When work opens a gap, add it here. Do not leave the list only in chat, a canvas or a local note.
