#!/bin/bash
# SPIKE: runs `phi run examples/lampwarden --bench` N times with the given environment, and
# keeps each JSON result with the load average and the busiest processes before the run.
# Usage: spike/run-bench.sh <name> <runs> <phi binary> [phi run options...]
# Environment: PHI_SPIKE_* (see crates/phi_render/src/spike.rs) and the driver variables.
set -u
name=$1; runs=$2; phi=$3; shift 3
root=$(cd "$(dirname "$0")/.." && pwd)
out=${SPIKE_RESULTS:-$root/../rs-results}/$name
mkdir -p "$out"
for i in $(seq 1 "$runs"); do
  {
    echo "date: $(date -Is)"
    echo "loadavg: $(cat /proc/loadavg)"
    echo "env: $(env | grep -E '^(PHI_SPIKE|DRI_PRIME|__NV|__GLX|__EGL|MESA|__GL_|WGPU|DISPLAY)' | sort | tr '\n' ' ')"
    echo "busiest:"; ps -eo pcpu,comm --sort=-pcpu | sed -n 2,6p
  } > "$out/run$i.meta"
  PHI_SPIKE_BENCH_OUT="$out/run$i.json" timeout 300 "$phi" run "$root/examples/lampwarden" "$@" \
    > "$out/run$i.log" 2>&1
  echo "$name run $i exit $? load $(cut -d' ' -f1-3 /proc/loadavg)"
done
