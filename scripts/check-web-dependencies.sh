#!/usr/bin/env bash
# Fails if the web build (phi_web) depends on a crate that must not be in a browser.
# The live tools, QuickJS and the save files are desktop only. The Basic build has no GPU backend.
#
# Usage: scripts/check-web-dependencies.sh
set -euo pipefail

repository="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$repository"

forbidden=(phi_rpc phi_mcp phi_net rquickjs wesl wgsl-parse rayon symphonia tempfile)

found=0
desktop_audio="$(cargo tree --locked -p phi_audio -e normal --prefix none --format '{p}')"
if grep -Eq '^symphonia([ -]|$)' <<< "$desktop_audio"; then
  echo "The desktop audio plugin depends on symphonia." >&2
  found=1
fi
for backend in webgl webgpu basic; do
  # A failed cargo tree stops the script here, because set -e covers an assignment.
  tree="$(cargo tree --locked -p phi_web --no-default-features --features "$backend" \
    --target wasm32-unknown-unknown -e normal --prefix none --format '{p}')"
  mapfile -t crates < <(printf '%s\n' "$tree" | awk 'NF { print $1 }' | sort -u)
  for crate in "${forbidden[@]}"; do
    if printf '%s\n' "${crates[@]}" | grep -Fxq "$crate"; then
      echo "The $backend web build depends on $crate." >&2
      found=1
    fi
  done

  for physics in rapier2d rapier3d; do
    physics_features="$(cargo tree --locked -p phi_web --no-default-features --features "$backend" \
      --target wasm32-unknown-unknown -e features -i "$physics")"
    if ! grep -Fq "$physics feature \"enhanced-determinism\"" <<< "$physics_features"; then
      echo "The $backend web build does not use deterministic $physics." >&2
      found=1
    fi
    if grep -Fq "$physics feature \"simd8\"" <<< "$physics_features"; then
      echo "The $backend web build enables the $physics simd8 feature." >&2
      found=1
    fi
  done

  audio_features="$(cargo tree --locked -p phi_web --no-default-features --features "$backend" \
    --target wasm32-unknown-unknown -e features -i cpal)"
  if ! grep -Fq 'cpal feature "wasm-bindgen"' <<< "$audio_features"; then
    echo "The $backend web build does not enable the cpal WebAudio feature." >&2
    found=1
  fi

  if [ "$backend" = basic ]; then
    build_tree="$(cargo tree --locked -p phi_web --no-default-features --features basic \
      --target wasm32-unknown-unknown -e normal,build --prefix none --format '{p}')"
    mapfile -t build_crates < <(printf '%s\n' "$build_tree" | awk 'NF { print $1 }' | sort -u)
    for crate in phi_render_wgpu wgpu wgpu-core wgpu-hal naga wesl glyphon; do
      if printf '%s\n' "${build_crates[@]}" | grep -Fxq "$crate"; then
        echo "The Basic web build depends on $crate." >&2
        found=1
      fi
    done
    if ! printf '%s\n' "${crates[@]}" | grep -Fxq phi_render_cpu; then
      echo "The Basic web build does not use the CPU renderer." >&2
      found=1
    fi
    continue
  fi

  if printf '%s\n' "${crates[@]}" | grep -Fxq phi_render_cpu; then
    echo "The $backend web build also depends on phi_render_cpu." >&2
    found=1
  fi

  features="$(cargo tree --locked -p phi_web --no-default-features --features "$backend" \
    --target wasm32-unknown-unknown -e features -i wgpu)"
  other=webgl
  if [ "$backend" = webgl ]; then
    other=webgpu
  fi
  if ! grep -Fq "wgpu feature \"$backend\"" <<< "$features"; then
    echo "The $backend web build does not enable $backend." >&2
    found=1
  fi
  if grep -Fq "wgpu feature \"$other\"" <<< "$features"; then
    echo "The $backend web build also enables $other." >&2
    found=1
  fi
done
exit "$found"
