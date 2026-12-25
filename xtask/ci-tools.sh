#!/usr/bin/env bash
# Installs the tools a CI job needs. Usage: ci-tools.sh <just|rust|pnpm|laravel>...
# Run from the repository root on a GitHub-hosted x86_64 Linux runner.
set -euo pipefail

bin="$RUNNER_TEMP/bin"
mkdir -p "$bin"
echo "$bin" >> "$GITHUB_PATH"

download() { # url sha256 target
  curl -fsSL --retry 3 "$1" -o "$3"
  echo "$2  $3" | sha256sum -c -
}

for tool in "$@"; do
  archive="$RUNNER_TEMP/$tool.tar"
  case "$tool" in
    just)
      download https://github.com/casey/just/releases/download/1.59.0/just-1.59.0-x86_64-unknown-linux-musl.tar.gz \
        409044617b6f06517c1035e55ca38c8c856ff8b650e41bc2aa1ef82d5903a23e "$archive"
      tar -xzf "$archive" -C "$bin" just
      ;;
    rust)
      rustup toolchain install # pinned in rust-toolchain.toml
      ;;
    pnpm)
      npm install --global --prefix "$RUNNER_TEMP" "$(node -p "require('./package.json').packageManager")"
      ;;
    laravel)
      download https://github.com/laravel/cli-releases/releases/download/v0.5.5/laravel-cli-x86_64-unknown-linux-gnu.tar.xz \
        d0c3a526a409e2e078c12a26f1d8df258bd4a59d35dba0bd09b63119b80d1e60 "$archive"
      tar -xJf "$archive" --strip-components=1 -C "$bin" laravel-cli-x86_64-unknown-linux-gnu/laravel
      ;;
    *)
      echo "Unknown tool: $tool" >&2
      exit 1
      ;;
  esac
done
