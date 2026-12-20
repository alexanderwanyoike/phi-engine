#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
example=examples/material_gallery
cargo run --locked -q -p phi_cli -- types "$example" --check
cargo run --locked -q -p phi_cli -- run "$example" --render-level standard --frames 2 \
    --size 640x360 --screenshot "$example/reference-2.png"
cargo run --locked -q -p phi_cli -- run "$example" --render-level full --frames 2 \
    --size 640x360 --screenshot "$example/reference-full-2.png"
cargo run --locked -q -p phi_cli -- build --web "$example" --out tests/web/page/material-gallery-build
