#!/bin/sh
# Installs phi from a GitHub release of Phi Engine, after a check of its SHA-256.
#
#   curl --proto '=https' --tlsv1.2 -fsSL https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.sh | sh
#
# The installer adds the folder of phi to PATH in the config of your shell. To change no file:
#
#   curl ... | sh -s -- --no-modify-path
#
# PHI_INSTALL_DIR sets the folder for phi (default ~/.phi/bin).
# PHI_DOWNLOAD_URL sets the address of the release files (the tests use a local server).
set -eu

# scripts/install/stage.sh writes these two values into the release copy of this script.
PHI_VERSION='@PHI_VERSION@'
PHI_MIN_GLIBC='@PHI_MIN_GLIBC@'

say() {
  printf 'phi install: %s\n' "$1"
}

fail() {
  printf 'phi install: error: %s\n' "$1" >&2
  exit 1
}

find_target() {
  arch="$(uname -m)"
  case "$(uname -s)" in
    Linux) os=unknown-linux-gnu ;;
    Darwin)
      os=apple-darwin
      # In a Rosetta shell on Apple Silicon, uname -m gives x86_64.
      if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then
        arch=arm64
      fi
      ;;
    *) fail "Phi has no release for $(uname -s). Use install.ps1 on Windows." ;;
  esac
  case "$arch" in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=aarch64 ;;
    *) fail "Phi has no release for the $arch processor." ;;
  esac
  echo "$arch-$os"
}

check_glibc() {
  found="$(ldd --version 2>&1 | head -n 1 | awk '{ print $NF }')"
  case "$found" in
    [0-9]*.[0-9]*) ;;
    *) fail "This Phi needs glibc $PHI_MIN_GLIBC or later, and this system has no glibc." ;;
  esac
  if ! printf '%s\n%s\n' "$PHI_MIN_GLIBC" "$found" | awk -F . '
    NR == 1 { major = $1; minor = $2 }
    NR == 2 { exit !($1 > major || ($1 == major && $2 >= minor)) }'; then
    fail "This Phi needs glibc $PHI_MIN_GLIBC or later, and this system has $found."
  fi
}

# Only the local server of the tests uses HTTP. Its address is a host, a port number and a path.
check_address() {
  case "$1" in
    https://*) return ;;
    http://127.0.0.1:* | http://localhost:*)
      port="${1#http://*:}"
      port="${port%%/*}"
      case "$port" in
        '' | *[!0-9]*) ;;
        *) return ;;
      esac
      ;;
  esac
  fail "The download address must use HTTPS: $1"
}

download() {
  case "$1" in
    https://*) protocols='=https' ;;
    *) protocols='=http' ;;
  esac
  if command -v curl >/dev/null 2>&1; then
    curl --proto "$protocols" --tlsv1.2 -fsSL -o "$2" "$1" || fail "The installer cannot download $1"
  elif command -v wget >/dev/null 2>&1; then
    wget -q -O "$2" "$1" || fail "The installer cannot download $1"
  else
    fail 'The installer needs curl or wget to download phi.'
  fi
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d ' ' -f 1
  else
    fail 'The installer needs sha256sum or shasum to check the download.'
  fi
}

name_missing_libraries() {
  missing="$(ldd "$1" 2>/dev/null | awk '/not found/ { print $1 }' | tr '\n' ' ')"
  if [ -n "$missing" ]; then
    say "phi needs these libraries: $missing"
    say 'Debian and Ubuntu: sudo apt-get install libasound2 libudev1'
    say 'Fedora: sudo dnf install alsa-lib systemd-libs'
    say 'Arch: sudo pacman -S alsa-lib systemd-libs'
  fi
}

# As rustup does (src/cli/self_update/shell.rs), bash gets each startup file that exists, fish gets
# a conf.d file, and another shell gets .profile. zsh gets .zshrc, as bun does, where rustup uses
# .zshenv. Bash with no startup file gets a new .bashrc on Linux, where a terminal starts an
# interactive shell, and .profile on macOS, where a terminal starts a login shell.
shell_configs() {
  case "$(basename "${SHELL:-sh}")" in
    zsh) echo "${ZDOTDIR:-$HOME}/.zshrc" ;;
    bash)
      found=no
      for file in "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.bashrc"; do
        if [ -f "$file" ]; then
          echo "$file"
          found=yes
        fi
      done
      if [ "$found" = no ]; then
        if [ "$(uname -s)" = Darwin ]; then echo "$HOME/.profile"; else echo "$HOME/.bashrc"; fi
      fi
      ;;
    fish) echo "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/phi.fish" ;;
    *) echo "$HOME/.profile" ;;
  esac
}

# Gives the folder as $HOME/... when it is in the home folder, as rustup and bun do. The line
# then stays correct when the home folder moves.
config_folder() {
  case "$1" in
    "$HOME"/*) echo "\$HOME/${1#"$HOME"/}" ;;
    *) echo "$1" ;;
  esac
}

# The PATH line for the config file $2 that adds the folder $1.
path_line() {
  case "$2" in
    *.fish) echo "if not contains \"$1\" \$PATH; set -gx PATH \"$1\" \$PATH; end" ;;
    *) echo "export PATH=\"$1:\$PATH\"" ;;
  esac
}

add_to_path() {
  folder="$(config_folder "$1")"
  shell_configs | while IFS= read -r config; do
    line="$(path_line "$folder" "$config")"
    if [ -f "$config" ] && grep -qxF "$line" "$config"; then
      continue
    fi
    # The shell itself reports a failed redirection, so only a group can hide that error.
    if [ "$modify_path" = yes ] &&
      mkdir -p "$(dirname "$config")" 2>/dev/null &&
      { printf '\n# Added by the phi installer\n%s\n' "$line" >> "$config"; } 2>/dev/null; then
      say "Added $folder to PATH in $config"
    else
      say "To use phi, add this line to $config:"
      printf '  %s\n' "$line"
    fi
  done
  say 'Open a new terminal to use phi.'
}

# True when each shell config has the PATH line for the folder $1.
configs_have_line() {
  folder="$(config_folder "$1")"
  shell_configs | {
    while IFS= read -r config; do
      line="$(path_line "$folder" "$config")"
      if [ ! -f "$config" ] || ! grep -qxF "$line" "$config"; then
        exit 1
      fi
    done
  }
}

warn() {
  printf 'phi install: warning: %s\n' "$1" >&2
}

# The shell of the user runs the first phi on PATH, and it can be an older phi from cargo install.
# The line at the end of the config puts the folder first, so a new terminal runs the new phi,
# unless the folder is already on PATH after the other phi.
warn_other_phi() {
  found="$(command -v phi 2>/dev/null || true)"
  if [ -z "$found" ] || [ "$found" = "$1/phi" ]; then
    return
  fi
  case ":$PATH:" in
    *":$1:"*) ;;
    *)
      if configs_have_line "$1"; then
        say "This terminal still runs $found. A new terminal runs the new phi."
        return
      fi
      ;;
  esac
  other_version="$("$found" --version 2>/dev/null || echo 'an unknown version')"
  warn "phi in this terminal is $found ($other_version), not the new $1/phi."
  case "$found" in
    */.cargo/bin/phi) warn 'To remove the old phi, run: cargo uninstall phi_cli' ;;
    *) warn "Remove the old phi, or put $1 first on PATH." ;;
  esac
}

modify_path=yes
for option in "$@"; do
  case "$option" in
    --no-modify-path) modify_path=no ;;
    *) fail "unknown option $option. The installer takes only --no-modify-path." ;;
  esac
done

target="$(find_target)"
case "$target" in
  *-linux-gnu) check_glibc ;;
esac

base_url="${PHI_DOWNLOAD_URL:-https://github.com/alexanderwanyoike/phi-engine/releases/download/v$PHI_VERSION}"
check_address "$base_url"
install_dir="${PHI_INSTALL_DIR:-$HOME/.phi/bin}"
archive="phi_cli-$target.tar.gz"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
# dash runs the EXIT trap only after an exit.
trap 'exit 1' INT TERM HUP

say "Downloading Phi $PHI_VERSION for $target"
download "$base_url/$archive" "$work/$archive"
download "$base_url/sha256.sum" "$work/sha256.sum"

expected="$(awk -v file="$archive" '$2 == file || $2 == "*" file { print $1; exit }' "$work/sha256.sum")"
if [ -z "$expected" ]; then
  fail "sha256.sum has no line for $archive. The installer changed nothing."
fi
actual="$(sha256_of "$work/$archive")"
if [ "$actual" != "$expected" ]; then
  fail "The SHA-256 of $archive is $actual, and the release says $expected. The installer changed nothing."
fi

mkdir "$work/files"
tar -xzf "$work/$archive" -C "$work/files" 2>/dev/null || fail "$archive is not a valid archive. The installer changed nothing."
new_phi="$(find "$work/files" -type f -name phi | head -n 1)"
if [ -z "$new_phi" ]; then
  fail "$archive has no phi. The installer changed nothing."
fi

# The new phi starts from the install folder, because some systems do not run programs from /tmp.
mkdir -p "$install_dir" || fail "The installer cannot make $install_dir"
staged_phi="$install_dir/phi.new"
if ! cp "$new_phi" "$staged_phi" || ! chmod +x "$staged_phi"; then
  rm -f "$staged_phi"
  fail "The installer cannot write $staged_phi. The installer changed nothing."
fi
if ! version="$("$staged_phi" --version 2>&1)"; then
  name_missing_libraries "$staged_phi"
  rm -f "$staged_phi"
  fail "The new phi does not start ($version). The installer changed nothing."
fi
mv -f "$staged_phi" "$install_dir/phi" || fail "The installer cannot replace $install_dir/phi"
say "Installed $version in $install_dir"
add_to_path "$install_dir"
warn_other_phi "$install_dir"
