# Moox Runtime

Shared process entry for Moox apps. Every app starts here:

```rust
moox_runtime::run(app::configure)
```

The crate is product code. It does not depend on `xtask`. Apps keep their composition in `src/app.rs`. In this monorepo, generate writes `src/main.rs` so the binary calls this entry.

| Mode | Behavior |
| --- | --- |
| Local / Herd | Prepare the process, boot Laravel, serve or run the requested command. |
| `--moox-validate` | Require `MOOX_MODE=validation`, boot against `MOOX_RELEASE_DIR`, check `public/` and `resources/views`, print `MOOX_VALIDATION_OK`. |
| Production | Load `MOOX_RUNTIME_ENV_FILE` when `MOOX_MODE=production`, then write the current PID to `MOOX_READY_FILE` after boot. |

Validation boots the real application with disposable data and no production credentials. Success prints exactly `MOOX_VALIDATION_OK` on its own line and exits 0. Broader smoke tests belong in the crates as they appear. Any host can set the validation variables. In this monorepo, `xtask` does that.

The live app runs in the foreground, uses `MOOX_RELEASE_DIR` and `MOOX_DATA_DIR` when those variables are set, loads `runtime.env` only in production, writes its PID after boot when `MOOX_READY_FILE` is set, and handles normal shutdown signals. Missing `MOOX_*` variables do not block a normal start. In this monorepo, `xtask` waits for the ready marker; see the [root README](../../README.md#validation-and-readiness).

If `APP_BASE_PATH` is unset, the crate sets it from `MOOX_RELEASE_DIR`. A production host can also set `APP_BASE_PATH` to the live release directory, because Laravel reads `.env`, `public/` and `resources/` from that path.

Do not put app-specific routes, providers or frontend composition in this crate. Change the blueprint or a feature crate, then generate again.
