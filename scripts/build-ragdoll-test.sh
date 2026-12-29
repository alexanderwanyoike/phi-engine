#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/ragdolls
mkdir -p "$fixture/assets/models"
cargo run --locked -q -p phi_scene --example block_character_fixture -- "$fixture/assets/models/block.glb"
scripts/phi.sh types "$fixture" --check
scripts/phi.sh run "$fixture" --render-level standard --frames 60 \
    --screenshot "$fixture/screenshot.png"
cwebp -quiet -q 80 "$fixture/screenshot.png" -o "$fixture/screenshot.webp"
echo 'Ragdoll web build'
scripts/phi.sh build --web "$fixture" --out tests/web/page/ragdolls-build
