set shell := ["sh", "-eu", "-c"]
set windows-shell := ["cmd.exe", "/c"]

default:
    @just --list

# Display installed tool versions.
tools:
    git --version
    rustup --version
    rustc --version
    cargo --version
    cargo fmt --version
    cargo clippy --version
    node --version
    pnpm --version
    just --version

# Install dependencies from committed lockfiles.
setup: tools
    pnpm install --frozen-lockfile
    cargo fetch --locked

# Build all apps, a suite or an individual app.
build target="all":
    cargo run --locked -p xtask -- build "{{target}}"

# Validate existing release candidates.
validate target="all":
    cargo run --locked -p xtask -- validate "{{target}}"

# Schedule deployment of validated candidates (macOS/launchd or Linux/systemd).
deploy target="all":
    cargo run --locked -p xtask -- deploy "{{target}}"

# Develop all apps, a suite or an individual app.
dev target="all":
    cargo run --locked -p xtask -- dev "{{target}}"

# Build and run all apps, a suite or an individual app.
run target="all":
    cargo run --locked -p xtask -- run "{{target}}"

# Check Rust and TypeScript.
check:
    cargo check --workspace --locked
    pnpm -r --if-present run typecheck

# Run Rust and JavaScript tests.
test:
    cargo test --workspace --locked
    pnpm -r --if-present run test

# Check formatting and linting.
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    pnpm -r --if-present run lint

# Format Rust and frontend source files.
format:
    cargo fmt --all
    pnpm -r --if-present run format

# Run all quality gates.
verify: check test lint

# Apply database migrations for an individual app.
migrate app="moox":
    cargo run --locked -p "{{app}}" -- migrate

# Update workspace dependencies.
update:
    cargo update
    pnpm update -r

# Remove generated build artifacts. Stop dev/run processes first.
clean:
    cargo run --locked -p xtask -- clean
    cargo clean

# Remove generated website HTML caches.
clean-cache:
    cargo run --locked -p xtask -- clean-cache

# Remove build artifacts, HTML caches and local npm dependencies.
clean-all:
    cargo run --locked -p xtask -- clean-all
    cargo clean

# Display the Rust dependency tree.
tree app="moox":
    cargo tree --locked -p "{{app}}"

# Display Cargo workspace metadata.
metadata:
    cargo metadata --locked --format-version 1
