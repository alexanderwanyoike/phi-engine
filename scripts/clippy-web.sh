#!/usr/bin/env bash
# Runs Clippy for WebAssembly on the engine crates that build for the web and on phi_web,
# with the rules in scripts/clippy-web/clippy.toml. The web build has no live tools,
# so phi_engine is checked without its default features.
#
# Usage: scripts/clippy-web.sh
set -euo pipefail

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"

export CLIPPY_CONF_DIR="$repository/scripts/clippy-web"
for backend in webgl webgpu; do
  cargo clippy --locked --target wasm32-unknown-unknown --no-default-features \
    -p phi_core -p phi_names -p phi_asset -p phi_scene -p phi_input -p phi_audio -p phi_render -p phi_render_wgpu -p phi_script -p phi_storage -p phi_engine \
    -p phi_web --features "phi_web/$backend" \
    -- -D warnings
done

cargo clippy --locked --target wasm32-unknown-unknown --no-default-features \
  -p phi_render_cpu -p phi_engine --features phi_engine/basic \
  -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --no-default-features \
  --all-targets -p phi_web --features basic \
  -- -D warnings

for backend in webgl webgpu basic; do
  cargo clippy --locked --target wasm32-unknown-unknown --no-default-features \
    -p phi_engine -p phi_web --features "phi_web/$backend,phi_web/test_hooks" -- -D warnings
done
