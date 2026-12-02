#!/usr/bin/env bash
# Builds the files of the browser test page in tests/web/page/build: the phi_web engine
# and the Lampwarden project with its script bundle.
#
# Usage: scripts/build-web-test.sh
set -euo pipefail

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"

# The CLI writes the JavaScript bindings, and it must have the version of the crate.
crate_version="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3 }' Cargo.lock)"
cli_version="$(wasm-bindgen --version | awk '{ print $2 }')"
if [ "$cli_version" != "$crate_version" ]; then
  echo "wasm-bindgen $cli_version does not match the crate version $crate_version." >&2
  echo "Install it with: cargo install wasm-bindgen-cli --version $crate_version --locked" >&2
  exit 1
fi

out=tests/web/page/build
cargo build --locked --release --target wasm32-unknown-unknown -p phi_web
rm -rf "$out"
mkdir -p "$out/lampwarden/scenes"
wasm-bindgen --target web --out-dir "$out/pkg" target/wasm32-unknown-unknown/release/phi_web.wasm

cp examples/lampwarden/phi.toml "$out/lampwarden/"
cp examples/lampwarden/scenes/*.scene.json "$out/lampwarden/scenes/"
# The same bundle options as the desktop script host.
bun build examples/lampwarden/scripts/index.ts --target=browser --format=cjs \
  --outfile "$out/lampwarden/scripts.js"
