#!/usr/bin/env bash
# Writes the stack of each thread of a crashed program, from the core files that the kernel wrote.
# CI uses it after a test failure. It installs gdb and the debug symbols of the Vulkan loader, so do
# not run it on your own computer. If an install fails, the script continues with what it has.
#
# The kernel must write the core files as <folder>/core.%p.%E.
#
# Usage: scripts/core-traces.sh <folder with core files> <output folder>
set -uo pipefail

if [ "$#" -ne 2 ]; then
  echo "Usage: $0 <folder with core files> <output folder>" >&2
  exit 2
fi
out="$2"
shopt -s nullglob
cores=("$1"/core.*)
if [ "${#cores[@]}" -eq 0 ]; then
  echo "Found no core file. If a test stopped with a signal such as SIGSEGV, look at the step that sets the core pattern."
  exit 0
fi

sudo NEEDRESTART_SUSPEND=1 timeout 120 sh -c \
  "apt-get update -q && apt-get install -qy gdb ubuntu-dbgsym-keyring" > /dev/null
# Loaders before 1.4.345 have a rare crash, and gdb shows no names in the loader without these symbols.
codename="$(. /etc/os-release && echo "$VERSION_CODENAME")"
key=/usr/share/keyrings/ubuntu-dbgsym-keyring.gpg
for suite in "$codename" "$codename-updates"; do
  echo "deb [signed-by=$key] http://ddebs.ubuntu.com $suite main"
done | sudo tee /etc/apt/sources.list.d/ddebs.list > /dev/null
sudo NEEDRESTART_SUSPEND=1 timeout 120 sh -c \
  "apt-get update -q && apt-get install -qy libvulkan1-dbgsym" > /dev/null

mkdir -p "$out"
# A shared fault can crash many tests of one program with the same stack, so each program has one.
declare -A done_programs=()
for core in "${cores[@]}"; do
  name="${core##*/}"
  id="${name#core.}"
  pid="${id%%.*}"
  # The kernel writes the path of the program with "!" in place of "/".
  program="${id#*.}"
  program="${program//!//}"
  if [ -n "${done_programs[$program]:-}" ] || [ "${#done_programs[@]}" -ge 5 ]; then
    continue
  fi
  done_programs[$program]=1
  text="$out/$(basename "$program").$pid.txt"
  # The limit keeps the text of a stack overflow short.
  timeout 60 gdb -batch -ex "set pagination off" -ex "set backtrace limit 200" \
    -ex "thread apply all bt" -ex "info sharedlibrary" "$program" "$core" > "$text" 2>&1
  echo "::group::Stack of $(basename "$program") (process $pid)"
  cat "$text"
  echo "::endgroup::"
done
echo "Found ${#cores[@]} core files. The log has one stack for each program, for 5 programs at most."
