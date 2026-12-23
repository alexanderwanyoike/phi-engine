#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/sky-light-file
scripts/phi.sh types "$fixture" --check
scripts/phi.sh run "$fixture" --render-level standard --frames 2 \
    --screenshot "$fixture/reference-2.png"
cwebp -quiet -q 80 "$fixture/reference-2.png" -o "$fixture/screenshot.webp"
scripts/phi.sh build --web "$fixture" --out tests/web/page/sky-light-file-build
