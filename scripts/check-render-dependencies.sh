#!/usr/bin/env bash
# Checks that the frame interface can be built without a GPU or window backend.
set -euo pipefail

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"

forbidden=(wgpu glyphon naga wesl winit)
tree="$(cargo tree --locked -p phi_render --target all -e normal,build,dev --prefix none --format '{p}')"
mapfile -t crates < <(printf '%s\n' "$tree" | awk 'NF { print $1 }' | sort -u)

found=0
for crate in "${forbidden[@]}"; do
  if printf '%s\n' "${crates[@]}" | grep -Fxq "$crate"; then
    echo "The frame interface depends on $crate." >&2
    found=1
  fi
done
exit "$found"
