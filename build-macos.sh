#!/bin/sh
# CursorForge build script for macOS (Apple Silicon).
# Builds the release binary, then cleans up after itself by
# removing the cargo target directory (even if the build fails).
set -eu

# Make rustup-installed cargo available if it is not on PATH.
if [ -x "$HOME/.cargo/bin/cargo" ] && ! command -v cargo >/dev/null 2>&1; then
  PATH="$HOME/.cargo/bin:$PATH"
  export PATH
fi

cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo not found. Install Rust via https://rustup.rs" >&2
  exit 1
fi

cleanup() {
  rm -rf target
}

trap cleanup EXIT INT TERM

cargo build --release

echo "Done: release build finished; target/ removed."
