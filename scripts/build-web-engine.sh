#!/usr/bin/env bash
# Builds the Standard and Full engine files of a release phi into a folder.
# docs/ARCHITECTURE.md ("Engine files") tells why and how to build phi with them.
#
# Usage: scripts/build-web-engine.sh <output folder>
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $0 <output folder>" >&2
  exit 2
fi
# An absolute path, because cargo runs in the repository. realpath -m is only in GNU.
mkdir -p "$1"
out="$(CDPATH='' cd -- "$1" && pwd -P)"

repository="$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd -P)"
cd "$repository"
echo "CI check: a failed engine build must fail the result of CI" >&2
exit 1
cargo run --locked -q -p phi_cli -- build-web-engine "$out"
