#!/usr/bin/env bash
# Installs the release files of a workflow run on a computer with no Rust, and uses phi as a new
# developer does. Item 9 of the "Install Phi with one command" HLDD gives the steps.
#
# Usage: release-test.sh <release folder> <packed phi-engine package> <web-engine folder>
# The release folder has the archives, sha256.sum and the staged install.sh. The web-engine
# folder has the engine files that the web-engine job built for this release.
set -euo pipefail

absolute() { (cd "$(dirname "$1")" && printf '%s/%s\n' "$(pwd -P)" "$(basename "$1")"); }
release="$(absolute "$1")"
package="$(absolute "$2")"
engine="$(absolute "$3")"
work="$(mktemp -d)"
server_pid=''
cleanup() {
  if [ -n "$server_pid" ]; then kill "$server_pid" 2>/dev/null || true; fi
  rm -rf "$work"
}
trap cleanup EXIT

fail() {
  echo "FAIL: $*" >&2
  exit 1
}
step() { echo "== $*"; }
sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1; }

step 'The computer has no Rust and no Bun'
# The runner images put Rust and Bun in the home folder, and the macOS images also have
# Homebrew's rustup in opt/rustup, so the test removes these folders from PATH.
PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -vE '/\.?(cargo|rustup|bun)(/|$)' | paste -sd ':' -)"
export PATH
for tool in cargo rustc wasm-bindgen wasm-opt bun; do
  if command -v "$tool" >/dev/null; then fail "$tool is on PATH at $(command -v "$tool")"; fi
done

step 'Install phi with install.sh from a local server'
# The test changes the served archives later, so it serves a copy.
cp -R "$release" "$work/served"
port="$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
(cd "$work/served" && exec python3 -m http.server "$port" --bind 127.0.0.1 >/dev/null 2>&1) &
server_pid=$!
for _ in $(seq 50); do
  if curl -fsS "http://127.0.0.1:$port/sha256.sum" >/dev/null 2>&1; then break; fi
  sleep 0.1
done
install_dir="$work/home/.phi/bin"
# The installer gets a home folder in $work, so the test does not change the shell config of the computer.
run_installer() {
  curl -fsSL "http://127.0.0.1:$port/install.sh" |
    HOME="$work/home" PHI_DOWNLOAD_URL="http://127.0.0.1:$port" PHI_INSTALL_DIR="$install_dir" sh
}
run_installer
phi="$install_dir/phi"

step 'phi --version gives the release version'
version="$(sed -n "s/^PHI_VERSION='\(.*\)'\$/\1/p" "$release/install.sh")"
[ -n "$version" ] || fail "install.sh has no release version"
[ "$("$phi" --version)" = "phi $version" ] || fail "phi --version gives '$("$phi" --version)', not 'phi $version'"

templates="$("$phi" new --list | awk 'NF { print $1 }')"
[ -n "$templates" ] || fail 'phi new --list gave no templates'

step 'A build without Bun gives the Bun message'
# phi build --web checks Bun first, with the same message as phi run, and needs no GPU adapter.
first="$(printf '%s\n' "$templates" | head -n 1)"
"$phi" new "$work/no-bun" --template "$first" >/dev/null
if "$phi" build --web "$work/no-bun" --out "$work/no-bun-web" >"$work/no-bun.txt" 2>&1; then
  fail 'phi build --web passed with no Bun'
fi
grep -q 'Phi needs Bun' "$work/no-bun.txt" || fail "no Bun message: $(cat "$work/no-bun.txt")"

step 'Install Bun with its official command'
curl -fsSL https://bun.com/install | bash
PATH="$HOME/.bun/bin:$PATH"
bun --version

for template in $templates; do
  project="$work/projects/$template"
  step "phi new with the $template template"
  "$phi" new "$project" --template "$template"
  (
    cd "$project"
    # The SDK of this release is not on npm yet, so the project uses the packed SDK.
    node -e '
      const fs = require("node:fs");
      const manifest = require("./package.json");
      delete manifest.dependencies["phi-engine"];
      fs.writeFileSync("package.json", JSON.stringify(manifest, null, 2) + "\n");
    '
    yarn install --frozen-lockfile
    yarn add --silent --offline "phi-engine@file:$package"
  )

  step "A headless phi run of the $template project"
  if "$phi" run "$project" --screenshot "$work/$template.png" --frames 60 >"$work/run.txt" 2>&1; then
    test -s "$work/$template.png" || fail "phi run wrote no screenshot"
  elif grep -q 'no compatible GPU adapter found' "$work/run.txt"; then
    echo "SKIP: the headless phi run, because this runner has no GPU adapter."
  else
    cat "$work/run.txt"
    fail "phi run failed for the $template project"
  fi

  step "phi build --web of the $template project has the engine files of this release"
  "$phi" build --web "$project" --out "$work/web-$template"
  for file in phi_web_bg.wasm full/phi_web_bg.wasm basic/phi_web_bg.wasm; do
    [ "$(sha256 "$work/web-$template/$file")" = "$(sha256 "$engine/$file")" ] ||
      fail "$file of the web build is not the $file of the web-engine job"
  done
done

step 'A changed archive fails the checksum and leaves the old phi'
before="$(sha256 "$phi")"
for archive in "$work/served"/phi_cli-*; do printf 'x' >>"$archive"; done
set +e
run_installer >"$work/changed.txt" 2>&1
status=$?
set -e
[ "$status" = 1 ] || fail "the installer gave exit code $status for a changed archive: $(cat "$work/changed.txt")"
grep -q 'The SHA-256 of phi_cli-' "$work/changed.txt" || fail "no checksum message: $(cat "$work/changed.txt")"
[ "$(sha256 "$phi")" = "$before" ] || fail 'the installer changed the old phi'

echo 'All release checks passed.'
