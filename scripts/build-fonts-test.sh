#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/fonts
# The test fonts of phi_ui, so the repository keeps one copy of each font file.
mkdir -p "$fixture/fonts"
cp crates/phi_ui/tests/fonts/Bangers-Regular.ttf "$fixture/fonts/Bangers-Regular.ttf"
cp crates/phi_ui/tests/fonts/Bangers-OFL.txt "$fixture/fonts/Bangers-OFL.txt"
cp crates/phi_ui/tests/fonts/CapFromH-Regular.ttf "$fixture/fonts/CapFromH-Regular.ttf"
cargo run --locked -q -p phi_cli -- types "$fixture" --check
cargo run --locked -q -p phi_cli -- run "$fixture" --render-level standard --frames 2 \
    --screenshot "$fixture/reference-2.png"
cwebp -quiet -q 80 "$fixture/reference-2.png" -o "$fixture/screenshot.webp"
cargo run --locked -q -p phi_cli -- build --web "$fixture" --out tests/web/page/fonts-build
