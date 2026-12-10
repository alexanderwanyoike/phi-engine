#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/animation
mkdir -p "$fixture/assets/models"
cargo run --locked -q -p phi_scene --example animation_fixture -- "$fixture/assets/models/strip.glb"
cargo run --locked -q -p phi_cli -- types "$fixture" --check
cargo run --locked -q -p phi_engine --example animation_references -- "$fixture"
cwebp -quiet -q 80 "$fixture/reference-standard.png" -o "$fixture/screenshot.webp"
echo 'Skeletal animation web build'
cargo run --locked -q -p phi_cli -- build --web "$fixture" --out tests/web/page/animation-build
