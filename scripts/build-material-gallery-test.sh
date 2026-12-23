#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
example=examples/material_gallery
scripts/phi.sh types "$example" --check
scripts/phi.sh run "$example" --render-level standard --frames 2 \
    --size 640x360 --screenshot "$example/reference-2.png"
scripts/phi.sh run "$example" --render-level full --frames 2 \
    --size 640x360 --screenshot "$example/reference-full-2.png"
scripts/phi.sh build --web "$example" --out tests/web/page/material-gallery-build
