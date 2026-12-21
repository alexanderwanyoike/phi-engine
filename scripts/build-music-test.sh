#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
fixture=tests/web/fixtures/music
cargo run --locked -q -p phi_cli -- types "$fixture" --check
echo 'Music loop web build'
cargo run --locked -q -p phi_cli -- build --web "$fixture" --out tests/web/page/music-build
