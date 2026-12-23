# Moox Rust – xtask tooling

Drop-in tooling for the agreed monorepo. Merge the root files with your existing configuration; copy the entire `xtask/` crate. No globally installed cargo-watch or additional watcher is required. xtask also owns the technical Self-Evolving Architecture: AI and humans use the same build, validation and promotion commands.

## Bootstrap

Apps are generated from `/blueprints` into the gitignored `/apps` directory. Each generated app is a Cargo binary package. Its package name is its CLI target. A multi-binary app must declare `default-run`. Selected apps must have distinct executable names.

On a fresh checkout:

```sh
just tools
just setup
```

`just setup` generates `Cargo.lock`, creates missing apps with the current Laravel Rust skeleton, applies each blueprint and runs `pnpm install`. `Cargo.lock` stays local and gitignored. Recreate generated apps with `just rebuild` or `just rebuild <app>`, for example `just rebuild moox`. pnpm is required; on macOS install it with `brew install pnpm`.

## Build and development

```sh
just build
just build moox
just build datio
just build datio-worker
just validate datio-worker
# macOS/launchd or Linux/systemd:
just deploy datio-worker
just dev moox
just dev datio
just run laraverse
just verify
```

An exact app name takes precedence over a suite. Otherwise a suite selects the names with the matching hyphen-prefixed name (e.g. `datio-*`). Unknown targets fail.

`build` resolves the selected application packages using Cargo metadata and follows the normal dependency edges to local moox modules. It selects only enabled frontend packages and their pnpm workspace dependencies, builds their assets, then compiles each selected binary. The generated module manifest is app-specific. Shared frontend packages may be built again for another app. A successful release build stages the application executable and the frontend output in an app-specific candidate directory. The running release is never built in place.

Cargo metadata represents the workspace feature graph, not the exact per-invocation compilation graph. Optional features unified through another workspace member and target-specific dependencies can lead to conservative extra module selections. Per-app feature/platform-specific composition is not implemented. The current contract is the native local-path monorepo, not registry-installed UI packages.

## Fullstack module contract

For each local crate:

```toml
[package.metadata.moox]
rest = true
admin = "moox-core-admin"
website = "moox-core-website"
shell = "moox-webshell"
```

Unknown or missing keys are disabled by default (non-moox crates are not UI modules). `rest` is a boolean. `admin`, `website` and `shell` name packages in `/packages`. Vite runs in the package. `xtask` builds those packages and copies each package `dist/` to `crates/<crate>/admin/dist`, `website/dist` or `shell/dist`. The frontends are independent consumers of REST/SSE; website HTML rendering is Rust-native. Dynamic module activation, application-specific overrides and external package distribution are outside this first implementation.

`xtask` writes `modules.json` inside each app build output before building and exposes these environment variables to the frontend build scripts, Cargo builds and managed app processes:

| Variable | Meaning |
| --- | --- |
| `MOOX_APP` | Selected application Cargo package name |
| `MOOX_MODULES_FILE` | Absolute path to generated module manifest |
| `MOOX_BUILD_DIR` | Application-specific generated output directory (temporary for release builds) |
| `MOOX_RELEASE_DIR` | Relocated candidate or live release directory at runtime |
| `MOOX_DATA_DIR` | Application-owned persistent data directory, or disposable validation data |
| `MOOX_MODE` | Explicit production or validation mode where applicable |
| `MOOX_WORKSPACE_DIR` | Repository root for the production moox AI harness |
| `MOOX_READY_FILE` | Per-app native process readiness marker (production only) |
| `MOOX_RUNTIME_ENV_FILE` | Optional production configuration file outside the release, loaded by the app |

The manifest contains the names, local source directories, REST flags and optional admin, website and shell package paths for the selected moox modules. A named package must implement `build` and may implement `dev`. A Vite composition host must consume the manifest, generate or import the module registry, build the shared Admin SPA and optionally produce website JS/CSS. Set application-specific output paths and ports (including Vite `strictPort`) in its configuration. The backend must register modules, serve or embed the resulting assets, and configure its own React HMR URLs. If a Rust build script embeds assets, it must emit the corresponding `cargo:rerun-if-changed` and `cargo:rerun-if-env-changed` directives.

This explicit handoff is not an implemented Vite composition host, REST registration mechanism or template engine. The deployment mechanism is implemented in xtask. Generated Laravel apps honor the runtime contracts below through `moox-runtime`. xtask stages `public/`, `resources/`, `lang/`, `database/` and `storage/` into the relocatable candidate and sets `APP_BASE_PATH` to the live release directory. Build errors in declared build scripts are fatal; absent scripts are allowed for source-only packages.

## Dev and run

- `dev` compiles the chosen apps and starts their binaries from temporary copies, so Cargo can replace the original binaries (including on Windows).
- `notify` watches selected local Rust application/dependency source paths and website templates. Changes are debounced and all selected apps are rebuilt. Cargo build-dependencies are watched but are not registered as runtime UI modules. New custom source directories beyond the conventional paths need an additional watch rule.
- JS/TS and CSS edits are left to the package's own Vite dev process; pnpm starts only selected packages declaring a `dev` script. Source-only frontend libraries are handled by the composition host. If no Vite host is configured there is no HMR for those assets.
- A failed compilation keeps existing backend processes running; a successful compile stops them and starts the new ones. The dev supervisor does not perform health-checked release promotion. If a new process fails to start it is reported. Concurrent xtask sessions for the same app are not supported.
- `run` builds in release mode and launches the selected binaries in their app directories. Configure independent ports, databases, secrets and environment per app before running a suite/all apps. Ctrl-C terminates supervised process groups. These are local development commands, not a production service manager.
- Copies assume self-contained Rust executables plus normal OS dependencies. Additional native DLLs or external frontend assets need app-specific distribution support.

## Self-Evolving Architecture

```text
Developer / moox AI
         │
         ▼
       xtask
         │
         ├── build    → isolated release candidate
         ├── validate → quality gates + candidate smoke test
         └── deploy   → independent job → live app
```

The same commands are used by the human developer and by moox AI:

```sh
just build moox
just validate moox
just deploy moox
```

All three accept `all`, suite names and individual app names. No tag, package publication or commit is needed. A Git repository with valid committed lockfiles and the generated-directory ignore rules is expected. The source fingerprint includes tracked and non-ignored untracked files, so do not track generated outputs, runtime secrets, databases or caches. Git submodules and symlinked source entries are not supported by this first fingerprint implementation.

### Build, validation and promotion

| Stage | Responsibility |
| --- | --- |
| Build | Build the selected frontend packages, compile the Rust app and stage the executable and assets in a temporary directory. Replace the previous development candidate only on successful staging. Record the source fingerprint and SHA-256 release fingerprint. Invalidate previous validation on each build attempt. |
| Validate | Require an unchanged source fingerprint, run formatting, release Clippy and Rust tests for the app, its local dependencies and xtask; run selected frontend typecheck/lint/test scripts when declared. Boot the exact release candidate in a disposable validation environment and require a positive acknowledgement. Recheck both fingerprints and record validation. |
| Deploy | Check that the release still matches its successful validation receipt. Queue a separate user-service-manager job (launchd on macOS, systemd on Linux), independently of the app being replaced. The worker rechecks the exact fingerprint, stops the old service, swaps directories, starts the new service and waits for readiness. |

Source identity is deliberately conservative across the monorepo. Editing another app before validation may require a new build, but a successfully validated, unchanged candidate can be deployed even after the mutable source tree advances. This is a local consistency check rather than a hermetic build or a security boundary: do not modify sources during builds/tests, and treat build scripts, toolchain and application code as trusted.

```text
apps/moox/
├── Cargo.toml
├── src/
├── build/
│   ├── candidate/
│   │   ├── bin/moox
│   │   ├── modules.json
│   │   └── ...
│   ├── candidate.json
│   └── validated.json
├── live/
├── rollback/       (temporary, only during promotion)
├── data/
├── .runtime/       (readiness and macOS process logs)
└── runtime.env
```

Only source is tracked. The release tree must be relocatable and self-contained: embed the frontend assets/templates in the binary or write all external runtime assets into the supplied `MOOX_BUILD_DIR` at build time. The app reads external assets relative to `MOOX_RELEASE_DIR` at runtime. Do not retain absolute staging paths or resolve assets from mutable crate directories in production. `modules.json` is a build-time composition handoff, not permission to load the mutable source tree at runtime. Rust builds must track build-environment and asset changes with Cargo rerun directives. Build/validation scripts must not mutate the existing live release or change the candidate while it is being validated.

### Application contract: validation

Each executable must implement `--moox-validate`:

1. Boot the real application in explicit validation mode using temporary configuration, isolated ports (or no external listeners), disposable data and test-only services.
2. Check startup, module registration, required resources/assets and application-specific smoke tests.
3. Print exactly `MOOX_VALIDATION_OK` on its own line **only after success**, then exit with code 0. Exit nonzero on any failure.

xtask starts that exact candidate binary with a 60-second timeout, clears inherited environment variables (except the Windows OS directory), sets `MOOX_MODE=validation`, passes the candidate path as `MOOX_RELEASE_DIR` and uses a disposable `MOOX_DATA_DIR` and working directory. This is not a network or filesystem sandbox; the application must not load production credentials, connect to production databases/queues or run destructive migrations in validation mode. The same applies to application test suites.

Generated Laravel apps implement this contract in `moox-runtime`: they boot in validation mode against the candidate release directory, check `public/` and `resources/views`, then print `MOOX_VALIDATION_OK`.

### Portable readiness contract

The build candidate smoke test and live application readiness are two separate gates. The same production readiness contract is used on macOS and Linux, including non-HTTP workers. The app:

- Runs in the foreground as the service manager's main process (no double-fork or daemonization).
- Uses `MOOX_RELEASE_DIR` for the relocatable runtime assets, `MOOX_DATA_DIR` for durable state, and optionally loads the production-only `runtime.env` file indicated by `MOOX_RUNTIME_ENV_FILE`. The app, not the OS service manager, interprets that file on both platforms. Do not load it during validation.
- After startup and application-specific readiness checks, atomically writes its own positive decimal process ID and a newline to the path in `MOOX_READY_FILE`.
- Handles normal shutdown signals, draining in-flight work within the service manager's stop timeout.

Generated Laravel apps call the readiness helper from `moox-runtime` after boot. The same helper remains in `xtask/integration/readiness.rs` for the disposable fixture:

```rust
signal_ready()?;
```

The helper is a reference integration, not linked to the missing application code. xtask deletes the old marker before each start, waits for up to 45 seconds for a fresh marker matching the **current managed main PID**, and requires the same ready PID to remain stable for two seconds. A stale PID or a process that merely started successfully is insufficient. This protocol requires neither HTTP nor systemd's `sd_notify`; it is not a continuous liveness monitor or a security boundary. A candidate that cannot satisfy it is restored to the candidate directory and the prior live release is recovered as described below.

### Deployment adapters

```text
xtask/src/deploy/
├── mod.rs       # native platform dispatch; unsupported-OS guard
├── common.rs    # status, cutover, readiness and recovery
├── macos.rs     # launchd user agents
└── linux.rs     # systemd user services
```

| Platform | Build / Validate / Dev | Self-Deployment |
| --- | --- | --- |
| macOS | Supported by design | launchd, logged-in graphical user |
| Linux | Supported by design | systemd user manager |
| Windows | Retained, not validated here | Explicitly not supported |

There is no globally installed moox supervisor. The app folder, Cargo package and native Unix binary name must match. Both adapters run the application as the repository owner, not root. The live working directory is the release directory; moox AI uses the explicitly provided `MOOX_WORKSPACE_DIR` as the working directory for its build commands.

#### macOS: launchd

Install the regular project toolchain and ensure the invoking terminal's PATH contains Rust/Cargo, Homebrew/pnpm and just. No additional service package, manual plist installation or sudo is required for the initial local deployment. Run from a logged-in macOS GUI session:

```sh
just build moox
just validate moox
just deploy moox
```

xtask automatically generates a LaunchAgent in `.xtask/launchd/com.moox.app.moox.plist`, uses the user domain `gui/$(id -u)`, validates the plist with the native `plutil -lint`, and bootstraps the service with `launchctl`. A separate one-shot agent, `com.moox.deploy.moox`, runs the detached deployment worker. Deployment and app agents have separate labels and process groups. xtask forwards the invoking PATH through the worker to the generated application agent, so moox AI can invoke the same toolchain later.

The generated application agent remains loaded for the current graphical login session, with automatic restart while loaded. After a successful deployment, optionally copy its generated plist to `~/Library/LaunchAgents/` if the application should automatically load at subsequent logins. Re-copy it if the generated configuration changes; xtask does not manage files in that user directory automatically. Without that optional installation, start the retained live release after a new login using:

```sh
launchctl bootstrap "gui/$(id -u)" "$PWD/.xtask/launchd/com.moox.app.moox.plist"
```

Inspect the deployment and app:

```sh
cat .xtask/deploy-moox.json
launchctl print "gui/$(id -u)/com.moox.app.moox"
launchctl print "gui/$(id -u)/com.moox.deploy.moox"
tail -n 100 .xtask/deploy-moox.log
tail -n 100 apps/moox/.runtime/stderr.log
```

An idle, completed one-shot agent is unloaded automatically before another deployment. If its worker was interrupted and has no terminal status, inspect the log, service state and the live/rollback directories before manually unloading it using `launchctl bootout "gui/$(id -u)/com.moox.deploy.moox"`. Never unload a running promotion worker merely to retry, nor deploy from two checkouts with the same app service label simultaneously. The launchd adapter uses the top-level program and PID fields of `launchctl print` (an OS diagnostic format, not a versioned API); unrecognized output fails closed and needs validation on your target macOS release. Headless LaunchDaemons/system-domain installation is not implemented.

#### Linux: systemd

For the first deployment, adapt the included `xtask/systemd/moox-app@.service` template by replacing `/ABSOLUTE/PATH/moox` with the absolute repository path (without whitespace). Install it as `~/.config/systemd/user/moox-app@.service`, adjust its toolchain PATH for your installation, and run:

```sh
systemctl --user daemon-reload
just build moox
just validate moox
just deploy moox
```

The supplied unit uses `Type=exec` (not `Type=notify`), bounded start/stop timeouts and the portable readiness marker. Replace any previous notify-based template before using this version. Use a user-service manager that is available to moox AI, including when no interactive login is present. If desired, enable the unit for subsequent boots **after a successful deployment** with `systemctl --user enable moox-app@moox.service`.

On Linux, xtask submits the detached worker as a transient service via `systemd-run --user`. Inspect the result:

```sh
cat .xtask/deploy-moox.json
journalctl --user -u moox-deploy-moox.service
systemctl --user status moox-app@moox.service
```

#### Shared asynchronous lifecycle

Deployment is asynchronous by design. xtask copies its own executable into an ignored temporary worker directory and the native service manager owns the worker independently of the app being replaced. The app can exit or be stopped without terminating this worker. A successful CLI exit means the submission was accepted, not that the new release is already live.

The shared status file records the candidate fingerprint and queued/running/succeeded/failed state. Native service state and logs remain authoritative if the worker itself is interrupted. Stop local `just dev` / `just run` sessions for the same target before deploying, so they cannot occupy its production ports.

Build, validation and promotion serialize via an OS file lock in the workspace (Rust 1.89+). The worker repeats candidate fingerprint verification after acquiring that lock. An app or suite deployment preflights every requested target, then promotes apps independently; it is not an atomic multi-app transaction. API compatibility between applications is still required.

### Temporary recovery

The old release stays in `live/` throughout the build and validation. Only after successful validation does the deployment worker stop the live service, move its directory to `rollback/`, move the candidate into `live/` and start it. The worker checks the portable readiness marker and an initial two-second stable-PID window. On startup failure it stops the candidate, moves it out of live, restores the previous release and attempts to restart it if it had been running. On success the previous release is discarded. There is a brief interruption during cutover; zero-downtime switching is not implemented.

If a power loss, kill, I/O error or failed recovery leaves `rollback/` behind, the next deployment deliberately refuses to overwrite it. Inspect the journal and restore the correct release before retrying. This is not a crash-transactional deployment or long-term release-history system. Database migrations must be explicitly managed; no automatic production migration or database rollback occurs. Both releases must support the current persistent database schema during cutover.

This is why the stable service and independent worker cannot share the same process group or service label. **moox AI decides when to evolve; xtask builds, validates and replaces.** A syntax error, failed gate or failed smoke test cannot authorize a new deployment through the normal command path.

## Cleanup

Stop running development processes before cleaning. `clean` removes app build directories, package dist directories and crate dist directories, then the just recipe runs Cargo clean. `clean-cache` only clears the conventional `apps/<app>/cache/html/` (future website cache); `clean-all` adds the corresponding node_modules directories. The tool does not delete database files, application data, backups, recovery directories, the deployment journal or production live deployments. A successful deployment removes only its own temporary rollback copy. Do not run clean/update or edit source concurrently with a deployment or build. Never put persistent data inside a generated directory. The cleanup convention does not discover arbitrary custom Vite output or cache locations.

## Verification

### Disposable native deployment fixture

The archive includes `xtask/integration/fixture/` for exercising the actual service managers before moox AI exists. Copy it into the monorepo as a temporary app (do not use a real application's data). On macOS, run as the normal logged-in user:

```sh
cp -R xtask/integration/fixture apps/deploy-fixture
cargo generate-lockfile
cargo fmt --all
just build deploy-fixture
just validate deploy-fixture
just deploy deploy-fixture
```

On Linux the same commands work after installing the updated systemd template. Wait for `.xtask/deploy-deploy-fixture.json` to report `succeeded` and inspect the app service. For a self-replacement drill, edit the fixture's `REPORT_READY` constant to `false`, then build and validate again. Instead of calling deploy from the terminal, create the test trigger:

```sh
just build deploy-fixture
just validate deploy-fixture
touch apps/deploy-fixture/data/request-deploy
```

The already-live fixture invokes `just deploy deploy-fixture` itself. The independent job must outlive the invoking process, reject the new startup after the readiness timeout and restore the old fixture. Inspect the failed deployment status and confirm that the old service is running. The fixture intentionally separates its isolated smoke-test acknowledgement from its production readiness failure to exercise the recovery path; never copy this simplified validation into a real app.

Stop the fixture before removing its source or generated runtime files. On macOS first ensure no deployment is queued/running, then unload the application and any idle one-shot worker:

```sh
launchctl bootout "gui/$(id -u)/com.moox.app.deploy-fixture"
launchctl bootout "gui/$(id -u)/com.moox.deploy.deploy-fixture"
```

On Linux, use `systemctl --user stop moox-app@deploy-fixture.service`. An already-unloaded transient job can be absent. Do not remove any live or rollback directories if a deployment is still in progress. After removing the fixture from the workspace, regenerate the normal lockfile.

### Source and platform checks

The source includes unit tests for target matching, the watch-path filter, candidate fingerprint changes, rejection of unvalidated candidates, successful/first-time promotion and restoration after failed readiness (mock service), stale and mismatched readiness PID rejection, plus macOS-specific tests for launchctl output parsing, XML escaping and native plutil validation of the generated LaunchAgent. In the actual monorepo, run:

```sh
cargo fmt --all
cargo check --locked -p xtask
cargo test --locked -p xtask
cargo clippy --locked -p xtask --all-targets -- -D warnings
just build moox
just build datio-worker
just dev datio-worker
# On disposable macOS and Linux integration environments, after implementing the app contracts:
just build moox
just validate moox
just deploy moox
```

Check that the Datio Worker manifest contains only its expected modules, that an intentionally broken Rust edit does not stop the running dev process, and that Ctrl-C also stops the selected frontend dev processes. Test these behaviors on each supported OS. For macOS and Linux deployments, verify that fresh installation succeeds, an intentional smoke-test failure blocks deployment, a changed candidate is rejected, missing or incorrect readiness PID restores the old live release, and self-replacement continues after the invoking service terminates. Run two successful deployments to verify the one-shot macOS agent is reaped before resubmission. Verify that moox AI can invoke cargo/pnpm/just from the live service environment. Do not test these failure paths against real production data. The pnpm directory-filter syntax was smoke-tested with pnpm 11.25.0 in a three-package fixture (only the selected package and its dependency built). TOML and JSON files were parsed successfully. The extended Rust source, tests and native deployment lifecycles have not been compiled or exercised in a real moox workspace. This environment still has no Rust toolchain, no macOS launchctl environment, and no actual application code. systemd-analyze could not initialize its verification environment in the previous revision. Test on disposable macOS and Linux setups before using the mechanism for live applications. Windows self-deployment is deliberately absent rather than claiming untested Windows service support.
