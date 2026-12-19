#!/usr/bin/env bash
# Writes the release version, and the glibc version of the Linux builds, into install.sh and
# install.ps1 in the current folder. The release workflow will run it as the build command of the
# two release files.
#
# Usage: scripts/install/stage.sh [dist folder, default target/distrib]
set -euo pipefail

install_folder="$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)"
repository="$(CDPATH='' cd -- "$install_folder/../.." && pwd -P)"
distrib="${1:-$repository/target/distrib}"

version="$(awk '/^\[workspace.package\]/ { s = 1; next } /^\[/ { s = 0 } s && /^version *=/ { gsub(/"/, "", $3); print $3 }' "$repository/Cargo.toml")"
if [ -z "$version" ]; then
  echo "stage.sh: Cargo.toml has no [workspace.package] version." >&2
  exit 1
fi

# The Linux builds give the oldest glibc that phi can use.
shopt -s nullglob
manifests=()
for manifest in "$distrib"/*-dist-manifest.json; do
  # The release also downloads the manifest of the plan job, which builds nothing.
  [ "$(basename "$manifest")" = plan-dist-manifest.json ] || manifests+=("$manifest")
done
if [ "${#manifests[@]}" -eq 0 ]; then
  echo "stage.sh: $distrib has no dist manifests." >&2
  exit 1
fi
glibc="$(jq -r '.systems[]?.build_environment.linux?.glibc_version? | select(. != null) | "\(.major).\(.series)"' "${manifests[@]}" | tr -d '\r' | sort -t . -k 1,1n -k 2,2n | tail -n 1)"
if [ -z "$glibc" ]; then
  echo "stage.sh: no dist manifest in $distrib gives a Linux glibc version." >&2
  exit 1
fi

sed -e "s/@PHI_VERSION@/$version/" -e "s/@PHI_MIN_GLIBC@/$glibc/" "$install_folder/install.sh" > install.sh
sed -e "s/@PHI_VERSION@/$version/" "$install_folder/install.ps1" > install.ps1
chmod +x install.sh
