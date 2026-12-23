# Moox Runtime

Shared process entry for generated Laravel apps. `xtask` writes `src/main.rs` so every app starts here:

```rust
moox_runtime::run(app::configure)
```

The crate owns the xtask runtime contract. Apps keep their composition in `src/app.rs`.

| Mode | Behavior |
| --- | --- |
| Local / Herd | Prepare the process, boot Laravel, serve or run the requested command. |
| `--moox-validate` | Require `MOOX_MODE=validation`, boot against `MOOX_RELEASE_DIR`, check `public/` and `resources/views`, print `MOOX_VALIDATION_OK`. |
| Production | Load `MOOX_RUNTIME_ENV_FILE` when `MOOX_MODE=production`, then write the current PID to `MOOX_READY_FILE` after boot. |

Validation boots the real application with disposable data and no production credentials. Success prints exactly `MOOX_VALIDATION_OK` on its own line and exits 0. Broader smoke tests belong in the crates as they appear.

The live app runs in the foreground, uses `MOOX_RELEASE_DIR` and `MOOX_DATA_DIR`, loads `runtime.env` only in production, writes its PID after boot and handles normal shutdown signals. xtask waits for that marker; see the [root README](../../README.md#validation-and-readiness).

If `APP_BASE_PATH` is unset, the crate sets it from `MOOX_RELEASE_DIR`. Deploy also sets `APP_BASE_PATH` to the live release directory, because Laravel reads `.env`, `public/` and `resources/` from that path.

Do not put app-specific routes, providers or frontend composition in this crate. Change the blueprint or a feature crate, then generate again.
