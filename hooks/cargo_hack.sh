#!/usr/bin/env bash
# Runs Clippy on every combination of each crate's features, like the node's hook. Extra args go to cargo hack.
# Pass --install to only install the pinned cargo-hack version.
set -euo pipefail

VERSION="0.6.48"
install_cmd=(cargo install cargo-hack --locked --version "$VERSION")

if [[ "${1:-}" == "--install" ]]; then
  exec "${install_cmd[@]}"
fi

current="$(cargo hack --version 2>/dev/null || echo "none")"

if [[ "$current" != "cargo-hack $VERSION" ]]; then
  echo "cargo-hack $VERSION required (found: $current). Install it with:" >&2
  echo "  ./hooks/cargo_hack.sh --install" >&2
  exit 1
fi

# `prebuilt` is always on, so the build scripts can download the bundle when `LBC_ROOT_DIR` isn't set.
CARGO_BUILD_WARNINGS="deny" exec cargo hack clippy \
  --manifest-path rust/Cargo.toml \
  --workspace \
  --feature-powerset \
  --all-targets \
  --features prebuilt \
  --ignore-unknown-features \
  --keep-going \
  "$@"
