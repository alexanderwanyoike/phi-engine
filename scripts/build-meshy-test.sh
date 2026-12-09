#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/meshy
mkdir -p "$fixture/assets/models"
cargo run --locked -q -p phi_scene --example meshy_fixture -- "$fixture/assets/models/meshy.glb"
cargo run --locked -q -p phi_cli -- types "$fixture"
echo 'Meshy model web build'
cargo run --locked -q -p phi_cli -- build --web "$fixture" --out tests/web/page/meshy-build
