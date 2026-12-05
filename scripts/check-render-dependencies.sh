#!/usr/bin/env bash
# Checks that the frame interface can be built without a GPU or window backend.
set -euo pipefail

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"

found=0
check_crate() {
  local crate="$1"
  shift
  local tree
  local -a crates
  tree="$(cargo tree --locked -p "$crate" --target all -e normal,build,dev --prefix none --format '{p}')"
  mapfile -t crates < <(printf '%s\n' "$tree" | awk 'NF { print $1 }' | sort -u)
  for dependency in "$@"; do
    if printf '%s\n' "${crates[@]}" | grep -Fxq "$dependency"; then
      echo "$crate depends on $dependency." >&2
      found=1
    fi
  done
}

check_crate phi_render wgpu glyphon naga wesl winit
check_crate phi_render_cpu wgpu glyphon naga wesl
exit "$found"
