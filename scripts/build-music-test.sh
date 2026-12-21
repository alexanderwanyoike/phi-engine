#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/music
cargo run --locked -q -p phi_cli -- types "$fixture" --check
cargo run --locked -q -p phi_cli -- run "$fixture" --render-level standard --frames 2 \
    --screenshot "$fixture/reference-2.png"
cwebp -quiet -q 80 "$fixture/reference-2.png" -o "$fixture/screenshot.webp"
echo 'Music loop web build'
cargo run --locked -q -p phi_cli -- build --web "$fixture" --out tests/web/page/music-build
