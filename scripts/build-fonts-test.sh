#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/fonts
# The test fonts of phi_ui, so the repository keeps one copy of each font file.
mkdir -p "$fixture/fonts"
cp crates/phi_ui/tests/fonts/Bangers-Regular.ttf "$fixture/fonts/Bangers-Regular.ttf"
cp crates/phi_ui/tests/fonts/Bangers-OFL.txt "$fixture/fonts/Bangers-OFL.txt"
cp crates/phi_ui/tests/fonts/Exo2-Variable.ttf "$fixture/fonts/Exo2-Regular.ttf"
cp crates/phi_ui/tests/fonts/Exo2-OFL.txt "$fixture/fonts/Exo2-OFL.txt"
scripts/phi.sh types "$fixture" --check
cwebp -quiet -q 80 "$fixture/captures/standard.png" -o "$fixture/screenshot.webp"
scripts/phi.sh build --web "$fixture" --out tests/web/page/fonts-build
