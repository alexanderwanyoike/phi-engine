#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/meshy
mkdir -p "$fixture/assets/models"
cargo run --locked -q -p phi_scene --example meshy_fixture -- "$fixture/assets/models/meshy.glb"
scripts/phi.sh types "$fixture"
scripts/phi.sh run "$fixture" --render-level standard --frames 2 \
    --screenshot "$fixture/reference-2.png"
scripts/phi.sh run "$fixture" --render-level full --frames 2 \
    --screenshot "$fixture/reference-full-2.png"
echo 'Meshy model web build'
scripts/phi.sh build --web "$fixture" --out tests/web/page/meshy-build
