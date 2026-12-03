#!/usr/bin/env bash
# Installs wasm-opt from an official binaryen release for Linux x86_64, and checks the
# download with the SHA-256 of that release. `phi build --web` runs wasm-opt.
#
# Usage: scripts/install-binaryen.sh <folder>
# Then put <folder>/bin on PATH.
set -euo pipefail

version=133
sha256=2dc9c7813f5375db93d96ead4b78222fcc3e2677bbb832297af4797782a37489

if [ "$#" -ne 1 ]; then
  echo "Usage: scripts/install-binaryen.sh <folder>" >&2
  exit 1
fi
if [ "$(uname -sm)" != "Linux x86_64" ]; then
  echo "This script installs binaryen only on Linux x86_64." >&2
  echo "Get it from https://github.com/WebAssembly/binaryen/releases" >&2
  exit 1
fi

folder="$1"
archive="$(mktemp)"
trap 'rm -f "$archive"' EXIT
curl --fail --silent --show-error --location --output "$archive" \
  "https://github.com/WebAssembly/binaryen/releases/download/version_$version/binaryen-version_$version-x86_64-linux.tar.gz"
echo "$sha256  $archive" | sha256sum --check --quiet
mkdir -p "$folder"
tar --extract --gzip --file "$archive" --directory "$folder" --strip-components=1
"$folder/bin/wasm-opt" --version
