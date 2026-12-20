#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/markers
mkdir -p "$fixture/assets/models"
cargo run --locked -q -p phi_scene --example block_character_fixture -- "$fixture/assets/models/block.glb"
cargo run --locked -q -p phi_cli -- types "$fixture" --check
cargo run --locked -q -p phi_cli -- run "$fixture" --render-level standard --frames 2 \
    --screenshot "$fixture/screenshot.png"
cwebp -quiet -q 80 "$fixture/screenshot.png" -o "$fixture/screenshot.webp"
echo 'Animation marker web build'
cargo run --locked -q -p phi_cli -- build --web "$fixture" --out tests/web/page/markers-build
