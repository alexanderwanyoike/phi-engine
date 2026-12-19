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
# The installs get a PATH with no other phi, such as a phi from cargo install on this computer.
clean_path=''
IFS=: read -ra path_folders <<< "$PATH"
for folder in "${path_folders[@]}"; do
  if [ ! -x "$folder/phi" ]; then clean_path="$clean_path${clean_path:+:}$folder"; fi
done
path_start=''
zdotdir=''
run_install() {
  set +e
  env -u ZDOTDIR -u XDG_CONFIG_HOME ${zdotdir:+"ZDOTDIR=$zdotdir"} \
    PATH="$path_start$clean_path" HOME="$home" SHELL="$install_shell" \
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

description='the installer gives no warning when no other phi is on PATH'
check test "$(grep -c 'warning' "$work/out.txt")" = 0

# The config gets the text $HOME and $PATH, not their values.
path_line="export PATH=\"\$HOME/.phi/bin:\$PATH\""
# The next installs use the shell $1 and a new home folder.
homes=0
use_shell() {
  install_shell="$1"
  homes=$((homes + 1))
  home="$work/homes/$homes"
  install_dir="$home/.phi/bin"
  mkdir -p "$home"
}
lines_in() { if [ -f "$2" ]; then grep -cxF "$1" "$2" || true; else echo 0; fi; }

description='a new install adds the PATH line once to .zshrc, and a second install does not add it again'
use_shell /bin/zsh
run_install
check test "$status" = 0
check test "$(lines_in "$path_line" "$home/.zshrc")" = 1
check grep -q "Added \$HOME/.phi/bin to PATH in $home/.zshrc" "$work/out.txt"
check grep -q 'Open a new terminal' "$work/out.txt"
run_install
check test "$(lines_in "$path_line" "$home/.zshrc")" = 1

# A macOS terminal starts a login shell, which does not read .bashrc. A new .bash_profile would
# stop bash from reading an existing .profile.
description='zsh with ZDOTDIR gets the PATH line in .zshrc of ZDOTDIR'
use_shell /bin/zsh
zdotdir="$home/zsh"
run_install
zdotdir=''
check test "$status" = 0
check test "$(lines_in "$path_line" "$home/zsh/.zshrc")" = 1
check test ! -e "$home/.zshrc"

description='bash with no startup file gets the PATH line in .bashrc, or in .profile on macOS'
if [ "$(uname -s)" = Darwin ]; then bash_config=.profile; else bash_config=.bashrc; fi
use_shell /bin/bash
run_install
run_install
check test "$(lines_in "$path_line" "$home/$bash_config")" = 1
check test "$(find "$home" -maxdepth 1 -type f | wc -l | tr -d ' ')" = 1

description='bash gets the PATH line once in each startup file that exists'
use_shell /usr/bin/bash
printf '# login\n' > "$home/.bash_profile"
printf '# terminal\n' > "$home/.bashrc"
run_install
run_install
check test "$(lines_in "$path_line" "$home/.bash_profile")" = 1
check test "$(lines_in "$path_line" "$home/.bashrc")" = 1
check test ! -e "$home/.bash_login"

description='fish gets the PATH line once in conf.d/phi.fish'
use_shell /usr/bin/fish
run_install
run_install
fish_line="if not contains \"\$HOME/.phi/bin\" \$PATH; set -gx PATH \"\$HOME/.phi/bin\" \$PATH; end"
check test "$(lines_in "$fish_line" "$home/.config/fish/conf.d/phi.fish")" = 1

description='another shell gets the PATH line in .profile'
use_shell /bin/dash
run_install
run_install
check test "$(lines_in "$path_line" "$home/.profile")" = 1

description='the installer writes the PATH line also when the folder is on PATH only in this terminal'
use_shell /bin/zsh
path_start="$install_dir:"
run_install
path_start=''
check test "$status" = 0
check test "$(lines_in "$path_line" "$home/.zshrc")" = 1

# root can write a read-only file.
if [ "$(id -u)" != 0 ]; then
  description='a read-only config gets no line, and the installer shows the line with no shell error'
  use_shell /bin/zsh
  printf '# fixed\n' > "$home/.zshrc"
  chmod 444 "$home/.zshrc"
  run_install
  check test "$status" = 0
  check test "$(cat "$home/.zshrc")" = '# fixed'
  check grep -q "add this line to $home/.zshrc" "$work/out.txt"
  check test "$(grep -cv '^phi install: \|^  export PATH=' "$work/out.txt")" = 0
fi

description='--no-modify-path changes no file and shows the line to add'
use_shell /bin/zsh
run_install --no-modify-path
check test "$status" = 0
check test -z "$(find "$home" -type f ! -path "$home/.phi/*")"
check grep -qxF "  $path_line" "$work/out.txt"
check grep -q "add this line to $home/.zshrc" "$work/out.txt"

stand_in="$work/build/phi_cli-$target/phi"

description='with a new PATH line, the installer says that only this terminal runs the cargo phi'
use_shell /bin/sh
mkdir -p "$home/.cargo/bin"
cp "$stand_in" "$home/.cargo/bin/phi"
path_start="$home/.cargo/bin:"
run_install
check test "$status" = 0
check grep -qF "phi install: This terminal still runs $home/.cargo/bin/phi. A new terminal runs the new phi." "$work/out.txt"
check test "$(grep -c 'warning' "$work/out.txt")" = 0

description='with --no-modify-path, the installer warns, with the path and the fix, when a cargo phi comes first'
cargo_bin="$home/.cargo/bin"
use_shell /bin/sh
path_start="$cargo_bin:"
run_install --no-modify-path
check test "$status" = 0
check grep -qF "warning: phi in this terminal is $cargo_bin/phi (phi 0.0.0-test), not the new $install_dir/phi." "$work/out.txt"
check grep -qF 'cargo uninstall phi_cli' "$work/out.txt"

description='the installer warns when its folder is already on PATH after a cargo phi'
path_start="$cargo_bin:$install_dir:"
run_install
check test "$status" = 0
check grep -qF "warning: phi in this terminal is $cargo_bin/phi (phi 0.0.0-test), not the new $install_dir/phi." "$work/out.txt"
check grep -qF 'cargo uninstall phi_cli' "$work/out.txt"

description='the installer gives no warning when the new phi comes first on PATH'
path_start="$install_dir:$cargo_bin:"
run_install
check test "$status" = 0
check test "$(grep -c 'warning' "$work/out.txt")" = 0

description='the installer warns with the path and the fix for another phi on PATH'
mkdir -p "$work/other"
cp "$stand_in" "$work/other/phi"
use_shell /bin/sh
path_start="$work/other:"
run_install --no-modify-path
check grep -qF "warning: phi in this terminal is $work/other/phi" "$work/out.txt"
check grep -qF "Remove the old phi, or put $install_dir first on PATH." "$work/out.txt"
path_start=''

description='an unknown option stops the install'
run_install --no-modify-paths
check test "$status" = 1
check grep -q 'unknown option --no-modify-paths' "$work/out.txt"

home="$work/home"
install_dir="$home/.phi/bin"
install_shell=/bin/sh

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
