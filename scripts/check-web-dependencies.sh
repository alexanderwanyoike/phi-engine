#!/usr/bin/env bash
# Fails if the web build of phi_engine depends on a crate that must not be in a browser.
# The live tools open network ports, and QuickJS and rodio are for the desktop only.
#
# Usage: scripts/check-web-dependencies.sh
set -euo pipefail

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"

forbidden=(phi_rpc phi_mcp phi_net rquickjs rodio)

# A failed cargo tree stops the script here, because set -e covers an assignment.
tree="$(cargo tree --locked -p phi_engine --no-default-features \
  --target wasm32-unknown-unknown -e normal --prefix none --format '{p}')"
mapfile -t crates < <(printf '%s\n' "$tree" | awk 'NF { print $1 }' | sort -u)

found=0
for crate in "${forbidden[@]}"; do
  if printf '%s\n' "${crates[@]}" | grep -Fxq "$crate"; then
    echo "The web build of phi_engine depends on $crate." >&2
    found=1
  fi
done
exit "$found"
