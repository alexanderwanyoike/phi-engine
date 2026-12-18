#!/usr/bin/env bash
# Tests install.sh with a fixture release on a local HTTP server.
# Usage: scripts/install/tests/test-install.sh
set -euo pipefail

tests="$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)"
install_folder="$(CDPATH='' cd -- "$tests/.." && pwd -P)"
work="$(mktemp -d)"
server_pid=''
cleanup() {
  if [ -n "$server_pid" ]; then kill "$server_pid" 2>/dev/null || true; fi
  rm -rf "$work"
}
trap cleanup EXIT

failures=0
check() {
  if "$@"; then echo "ok: ${description}"; else echo "FAIL: ${description}"; failures=$((failures + 1)); fi
}

target="$(rustc -vV | sed -n 's/^host: //p')"
archive="phi_cli-$target.tar.gz"

# The fixture release: an archive with a stand-in phi, sha256.sum and dist manifests.
mkdir -p "$work/build/phi_cli-$target" "$work/release" "$work/distrib"
rustc -O -o "$work/build/phi_cli-$target/phi" "$tests/fake_phi.rs"
tar -czf "$work/release/$archive" -C "$work/build" "phi_cli-$target"
sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1; }
write_checksums() { printf '%s  %s\n' "$(sha256 "$work/release/$archive")" "$archive" > "$work/release/sha256.sum"; }
write_checksums
printf '%s\n' '{"systems":{"build":{"build_environment":{"linux":{"glibc_version":{"major":2,"series":17}}}}}}' > "$work/distrib/x86_64-unknown-linux-gnu-dist-manifest.json"
# The release also downloads the manifest of the plan job, which ran on another computer.
printf '%s\n' '{"systems":{"plan":{"build_environment":{"linux":{"glibc_version":{"major":2,"series":99}}}}}}' > "$work/distrib/plan-dist-manifest.json"

stage() {
  mkdir -p "$work/staged"
  (cd "$work/staged" && "$install_folder/stage.sh" "$work/distrib")
}
stage

port="$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
(cd "$work/release" && exec python3 -m http.server "$port" --bind 127.0.0.1 >/dev/null 2>&1) &
server_pid=$!
for _ in $(seq 50); do
  if curl -fsS "http://127.0.0.1:$port/sha256.sum" >/dev/null 2>&1; then break; fi
  sleep 0.1
done

# Each install runs in a home folder in $work, so the tests never change the real shell config.
home="$work/home"
install_dir="$home/.phi/bin"
install_shell=/bin/sh
download_url="http://127.0.0.1:$port"
run_install() {
  set +e
  env -u ZDOTDIR -u XDG_CONFIG_HOME HOME="$home" SHELL="$install_shell" \
    PHI_DOWNLOAD_URL="$download_url" PHI_INSTALL_DIR="$install_dir" \
    sh "$work/staged/install.sh" "$@" > "$work/out.txt" 2>&1
  status=$?
  set -e
}

description='the staged installer has the glibc of the Linux builds, not of the plan job'
check grep -q "^PHI_MIN_GLIBC='2.17'\$" "$work/staged/install.sh"

description='the staged installer has the release version'
version="$(awk '/^\[workspace.package\]/ { s = 1; next } /^\[/ { s = 0 } s && /^version *=/ { gsub(/"/, "", $3); print $3 }' "$install_folder/../../Cargo.toml")"
check grep -q "^PHI_VERSION='$version'\$" "$work/staged/install.sh"

description='the installer puts phi in PHI_INSTALL_DIR and runs it'
run_install
check test "$status" = 0
check test -x "$install_dir/phi"
check grep -q 'phi 0.0.0-test' "$work/out.txt"

description='the installer shows the PATH help when the folder is not on PATH'
check grep -q "export PATH=\"$install_dir:\$PATH\"" "$work/out.txt"

description='a changed archive fails the checksum and leaves the old phi'
before="$(sha256 "$install_dir/phi")"
printf 'x' >> "$work/release/$archive"
run_install
check test "$status" = 1
check grep -q "SHA-256 of $archive" "$work/out.txt"
check test "$(sha256 "$install_dir/phi")" = "$before"

description='a missing sha256.sum line stops the install'
: > "$work/release/sha256.sum"
run_install
check test "$status" = 1
check grep -q "sha256.sum has no line for $archive" "$work/out.txt"
write_checksums

description='an HTTP address that is not the local server stops the install'
download_url='http://localhost:@example.com'
run_install
download_url="http://127.0.0.1:$port"
check test "$status" = 1
check grep -q 'The download address must use HTTPS' "$work/out.txt"

description='a damaged archive with a correct checksum stops the install with exit code 1'
cp "$work/release/$archive" "$work/good.tar.gz"
printf 'not an archive' > "$work/release/$archive"
write_checksums
run_install
check test "$status" = 1
check grep -q "phi install: error: $archive is not a valid archive" "$work/out.txt"
check test "$(sha256 "$install_dir/phi")" = "$before"
mv "$work/good.tar.gz" "$work/release/$archive"
write_checksums

description='a system with no SHA-256 tool stops the install'
mkdir -p "$work/tools"
for tool in uname ldd head awk curl mktemp rm mkdir tar gzip find cp mv chmod cut tr basename sysctl; do
  if command -v "$tool" >/dev/null 2>&1; then ln -sf "$(command -v "$tool")" "$work/tools/$tool"; fi
done
set +e
PATH="$work/tools" HOME="$home" SHELL="$install_shell" PHI_DOWNLOAD_URL="http://127.0.0.1:$port" PHI_INSTALL_DIR="$install_dir" "$(command -v sh)" "$work/staged/install.sh" > "$work/out.txt" 2>&1
status=$?
set -e
check test "$status" = 1
check grep -q 'The installer needs sha256sum or shasum' "$work/out.txt"

if [ "$(uname -s)" = Linux ]; then
  description='an older glibc than the build stops the install'
  printf '%s\n' '{"systems":{"build":{"build_environment":{"linux":{"glibc_version":{"major":9,"series":99}}}}}}' > "$work/distrib/x86_64-unknown-linux-gnu-dist-manifest.json"
  stage
  run_install
  check test "$status" = 1
  check grep -q 'This Phi needs glibc 9.99 or later' "$work/out.txt"
fi

if [ "$failures" -ne 0 ]; then
  echo "$failures checks failed. The last installer output:"
  cat "$work/out.txt"
  exit 1
fi
echo 'All installer checks passed.'
