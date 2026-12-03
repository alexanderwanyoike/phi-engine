#!/bin/bash
# SPIKE: builds one web engine variant of Lampwarden into <out>/<name>, from a copy of the
# Standard build that `phi build --web` made (<out>/standard), and prints its sizes.
# Usage: spike/web-variant.sh <out> <name> <phi_web features> [webgpu]
# webgpu: phi_render uses the wgpu "webgpu" feature in place of "webgl" (the Full level).
set -euo pipefail
out=$1; name=$2; features=$3; backend=${4:-webgl}
root=$(cd "$(dirname "$0")/.." && pwd)
toml=$root/crates/phi_render/Cargo.toml
cd "$root"
if [ "$backend" = webgpu ]; then
  sed -i 's/wgpu = { workspace = true, features = \["webgl"\], optional = true }/wgpu = { workspace = true, features = ["webgpu"], optional = true }/' "$toml"
  trap 'sed -i "s/features = \[\"webgpu\"\], optional = true }/features = [\"webgl\"], optional = true }/" "$toml"' EXIT
fi
start=$(date +%s)
cargo build --locked --profile web-release --target wasm32-unknown-unknown -p phi_web \
  --no-default-features --features "$features" 2>&1 | tail -3
wasm=$root/target/wasm32-unknown-unknown/web-release/phi_web.wasm
rm -rf "${out:?}/$name"; cp -r "$out/standard" "$out/$name"
wasm-bindgen --target web --no-typescript --out-dir "$out/$name" "$wasm"
wasm-opt -Oz "$out/$name/phi_web_bg.wasm" -o "$out/$name/phi_web_bg.wasm"
echo "$name built in $(( $(date +%s) - start )) s"
python3 "$root/spike/sizes.py" "$out/$name"
