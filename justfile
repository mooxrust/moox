set shell := ["sh", "-eu", "-c"]
set windows-shell := ["cmd.exe", "/c"]

default:
    @just --list

[private]
[positional-arguments]
_xtask +args:
    #!/usr/bin/env sh
    set -eu
    restore=0
    snapshot=
    if [ -f Cargo.lock ]; then
      for manifest in blueprints/*/Cargo.toml; do
        app=${manifest#blueprints/}
        app=${app%/Cargo.toml}
        if [ ! -f "apps/$app/Cargo.toml" ]; then
          restore=1
          break
        fi
      done
    fi
    if [ "$restore" -eq 1 ]; then
      snapshot=$(mktemp)
      cp Cargo.lock "$snapshot"
      cargo build --quiet -p xtask
      cp "$snapshot" Cargo.lock
      rm -f "$snapshot"
      status=0
      "${CARGO_TARGET_DIR:-target}/debug/xtask" "$@" || status=$?
      exit "$status"
    fi
    cargo run --quiet -p xtask -- "$@"

# Check pinned main dependencies and report newer releases.
deps:
    @just _xtask deps

# Display installed tool versions.
tools:
    git --version
    rustup --version
    rustc --version
    cargo --version
    cargo fmt --version
    cargo clippy --version
    node --version
    laravel --version
    just --version
    pnpm --version

# Generate apps from blueprints and install workspace dependencies.
setup: tools
    cargo run -p xtask -- generate all
    pnpm install

# Generate missing apps from blueprints.
generate target="all":
    cargo run -p xtask -- generate "{{target}}"

# Recreate generated apps from the current Laravel Rust skeleton.
rebuild target="all":
    cargo run -p xtask -- rebuild "{{target}}"

# Build all apps, a suite or an individual app.
build target="all":
    cargo run -p xtask -- build "{{target}}"

# Develop all apps, a suite or an individual app.
dev target="all":
    cargo run -p xtask -- dev "{{target}}"

# Build and run all apps, a suite or an individual app.
run target="all":
    cargo run -p xtask -- run "{{target}}"

# Check Rust and TypeScript.
check: check-rust check-frontend

check-rust:
    cargo check --workspace

check-frontend:
    pnpm -r --if-present run typecheck
    just client-check

# Run Rust and JavaScript tests.
test: test-rust test-worker test-frontend

test-rust:
    cargo test --workspace --exclude datio-worker

test-worker:
    cd apps/datio-worker && DATABASE_URL=postgres://postgres@127.0.0.1/datio_worker cargo test -p datio-worker

test-frontend:
    pnpm -r --if-present run test

# Check formatting and linting.
lint: lint-rust lint-frontend

lint-rust:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

lint-frontend:
    pnpm -r --if-present run lint

# Format Rust and frontend source files.
format:
    cargo fmt --all
    pnpm -r --if-present run format

# Run all quality gates.
verify: check test lint

# Apply database migrations for an individual app.
migrate app="moox":
    cd "apps/{{app}}" && cargo run -p "{{app}}" -- migrate

# Run the platform queue worker against the generated app.
queue-worker app="datio-worker":
    #!/bin/sh
    set -eu
    app="{{app}}"
    case "$app" in
        ''|*[!a-z0-9-]*) echo "Invalid app name: $app" >&2; exit 1 ;;
    esac
    [ -f "apps/$app/Cargo.toml" ] || { echo "Generate $app first." >&2; exit 1; }
    url=$(awk -F= '/^DATABASE_URL=/ { print $2; exit }' "apps/$app/.env")
    echo "Starting $app queue worker against $url"
    (cd "apps/$app" && APP_ENV=production cargo run --release -- moox-jobs:work)

# Run one platform scheduler against the generated app.
scheduler app="datio-worker":
    #!/bin/sh
    set -eu
    app="{{app}}"
    case "$app" in
        ''|*[!a-z0-9-]*) echo "Invalid app name: $app" >&2; exit 1 ;;
    esac
    [ -f "apps/$app/Cargo.toml" ] || { echo "Generate $app first." >&2; exit 1; }
    url=$(awk -F= '/^DATABASE_URL=/ { print $2; exit }' "apps/$app/.env")
    echo "Starting $app scheduler against $url"
    (cd "apps/$app" && APP_ENV=production cargo run --release -- schedule:work)

# Write STATUS.md, the index of issues in work/.
status:
    cargo run --quiet -p xtask -- status

# Validate work/ and check that STATUS.md is up to date.
work-check:
    @just _xtask work-check

# Report packages that build their own central UI component.
components-check:
    cargo run --quiet -p xtask -- components-check

# Compare admin and web component previews. Pass --update to write baselines.
[positional-arguments]
components-diff *args:
    cargo run --quiet -p xtask -- components-diff "$@"

# Create and publish an open issue. See just issue-create --help.
[positional-arguments]
issue-create +args:
    cargo run --quiet -p xtask -- issue-create "$@"

# Claim and publish an approved issue. See just issue-claim --help.
[positional-arguments]
issue-claim +args:
    cargo run --quiet -p xtask -- issue-claim "$@"

# Remove finished issues that nothing refers to. Use --dry-run to list them.
[positional-arguments]
issue-prune *args:
    cargo run --quiet -p xtask -- issue-prune "$@"

# List issues in this worktree and on local and cached remote branches.
issues scope="":
    cargo run --quiet -p xtask -- issues {{quote(scope)}}

# Show the reading list for a scope, including parents and blockers.
context scope:
    cargo run --quiet -p xtask -- context {{quote(scope)}}

# Validate branch changes against declared issue scopes.
scope:
    @just _xtask scope

# Compare committed OpenAPI specifications with origin/main.
openapi-check:
    cargo run --quiet -p xtask -- openapi-check

# Fail when the generated admin client does not match the committed OpenAPI file.
client-check:
    pnpm --filter moox-test run generate
    pnpm --filter moox-test run format
    git diff --exit-code -- packages/moox-test/src/generated

# Mirror Paraframe boards into design/ and show them in the browser.
design-pull board="":
    cargo run --quiet -p xtask -- design-pull {{quote(board)}}

# Update workspace dependencies.
update:
    cargo update
    pnpm update -r

# Remove generated build artifacts. Stop dev/run processes first.
clean:
    cargo run -p xtask -- clean
    cargo clean

# Remove generated website HTML caches.
clean-cache:
    cargo run -p xtask -- clean-cache

# Remove build artifacts, HTML caches and local npm dependencies.
clean-all:
    cargo run -p xtask -- clean-all
    cargo clean

# Display the Rust dependency tree.
tree app="moox":
    cargo tree -p "{{app}}"

# Display Cargo workspace metadata.
metadata:
    cargo metadata --format-version 1

# Register existing apps with Herd and enable HTTPS; no dev process stays open.
[positional-arguments]
herd-setup target="all":
    #!/bin/sh
    set -eu
    target="$1"
    if [ "$(uname -s)" != Darwin ]; then
        echo "Herd setup is for macOS; use just dev on Linux." >&2
        exit 1
    fi
    command -v herd >/dev/null || { echo "Install and start Laravel Herd first." >&2; exit 1; }
    case "$target" in
        ''|*[!a-z0-9-]*) echo "Invalid app or suite name: $target" >&2; exit 1 ;;
    esac
    cargo run -p xtask -- generate "$target"
    exact=false
    if [ "$target" != all ] && [ -f "apps/$target/Cargo.toml" ]; then
        exact=true
    fi
    found=false
    for manifest in apps/*/Cargo.toml; do
        [ -f "$manifest" ] || continue
        app="${manifest%/Cargo.toml}"
        name="${app##*/}"
        if [ "$target" != all ] && [ "$name" != "$target" ]; then
            [ "$exact" = false ] || continue
            case "$name" in "$target"-*) ;; *) continue ;; esac
        fi
        if [ ! -e "$app/herd.yml" ]; then
            echo "Generate $app before Herd setup." >&2
            exit 1
        fi
        site=$(awk '/^name:/ { print $2; exit }' "$app/herd.yml")
        echo "Setting up Herd: $app ($site)"
        (cd "$app" && herd link "$site" && herd secure "$site")
        found=true
    done
    [ "$found" = true ] || { echo "No existing apps match: $target" >&2; exit 1; }
    echo "Herd setup complete. Open a registered .test domain in your browser."

# Show local sites, certificates, and Herd-managed development processes.
herd-status:
    herd sites
    herd secured
    herd processes --all
