#!/usr/bin/env bash
# Builds the engine files of a release phi, phi_web_bg.wasm and phi_web.js, into a folder.
# It runs `phi build-web-engine`, which compiles the engine with the code of
# `phi build --web`, so that the two cannot use different arguments. Then build phi
# with the files in it:
#
#   scripts/build-web-engine.sh crates/phi_cli/web-engine
#   cargo build --release -p phi_cli --features prebuilt-web-engine
#
# Usage: scripts/build-web-engine.sh <output folder>
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $0 <output folder>" >&2
  exit 2
fi
# An absolute path, because cargo runs in the repository. realpath -m is only in GNU.
mkdir -p "$1"
out="$(cd "$1" && pwd -P)"

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"
cargo run --locked -q -p phi_cli -- build-web-engine "$out"
