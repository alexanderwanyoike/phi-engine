#!/usr/bin/env bash
# Builds the engine of the browser tests: phi_web with its test hooks (stepFixed, state and
# capture). phi build --web makes the shipped engine, which does not have them. The page in
# tests/web loads this engine with ?hooks, ?backend=basic&hooks for Basic or ?backend=full&hooks for WebGPU.
#
# Usage: scripts/build-web-test-hooks.sh <output folder> [basic|full]
set -euo pipefail

backend=webgl
hook_target=test-hooks
if [ "$#" -eq 2 ] && [ "$2" = basic ]; then
  backend=basic
  hook_target=test-hooks-basic
elif [ "$#" -eq 2 ] && [ "$2" = full ]; then
  backend=webgpu
  hook_target=test-hooks-full
elif [ "$#" -ne 1 ]; then
  echo "Usage: $0 <output folder> [basic|full]" >&2
  exit 2
fi
out="$1"

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
target="$(cd "$repository" && cargo metadata --locked --format-version 1 --no-deps | jq -er '.target_directory | strings')"

# Keep each raw engine separate while wasm-bindgen reads it.
target="$target/phi-web/$hook_target"
(cd "$repository" && cargo build --locked --profile web-release --target wasm32-unknown-unknown \
  --target-dir "$target" -p phi_web --no-default-features --features "$backend,test_hooks")
wasm-bindgen --target web --no-typescript --out-dir "$out" \
  "$target/wasm32-unknown-unknown/web-release/phi_web.wasm"
wasm-opt -Oz "$out/phi_web_bg.wasm" -o "$out/phi_web_bg.wasm"
