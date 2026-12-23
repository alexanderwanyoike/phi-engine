#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/portal
scripts/phi.sh types "$fixture" --check
for frame in 2 4 6; do
    scripts/phi.sh run "$fixture" --render-level standard --frames "$frame" \
        --screenshot "$fixture/reference-$frame.png"
done
cwebp -quiet -q 80 "$fixture/reference-4.png" -o "$fixture/screenshot.webp"
scripts/phi.sh build --web "$fixture" --out tests/web/page/portal-build
