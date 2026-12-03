#!/usr/bin/env bash
# Builds the engine of the browser tests: phi_web with its test hooks (stepFixed, state and
# capture). phi build --web makes the shipped engine, which does not have them. The page in
# tests/web loads this engine with ?hooks, and the game files of the shipped build.
#
# Usage: scripts/build-web-test-hooks.sh <output folder>
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $0 <output folder>" >&2
  exit 2
fi
out="$1"

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
target="$(cd "$repository" && cargo metadata --locked --format-version 1 --no-deps | jq -r .target_directory)"

# The shipped build uses the same profile, so only phi_engine and phi_web compile again.
(cd "$repository" && cargo build --locked --profile web-release --target wasm32-unknown-unknown \
  -p phi_web --features test_hooks)
wasm-bindgen --target web --no-typescript --out-dir "$out" \
  "$target/wasm32-unknown-unknown/web-release/phi_web.wasm"
