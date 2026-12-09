#!/usr/bin/env bash
# Makes a project from each template with `phi new`, as a developer would, and checks it.
# The work folder must be outside the repository, so that the project cannot find the
# repository node_modules and must use the packed phi-engine package.
#
# Usage: scripts/check-new-projects.sh <phi binary> <empty work folder outside the repository>
set -euo pipefail

phi="$(realpath "$1")"
work="$(realpath -m "$2")"
# Physical paths, so that a symbolic link cannot hide a work folder inside the repository.
repository="$(cd "$(dirname "$0")/.." && pwd -P)"

case "$work/" in
  "$repository"/*)
    echo "The work folder must be outside the repository: $work" >&2
    exit 1
    ;;
esac
mkdir -p "$work"
if [ -n "$(ls -A "$work")" ]; then
  echo "The work folder must be empty: $work" >&2
  exit 1
fi

(cd "$repository/sdk" && npm pack --pack-destination "$work" >/dev/null)
shopt -s nullglob
package=("$work"/phi-engine-*.tgz)
if [ "${#package[@]}" -ne 1 ]; then
  echo "npm pack did not make one phi-engine package in $work." >&2
  exit 1
fi

# A failed `phi new --list` stops the script here, because set -e covers an assignment.
listing="$("$phi" new --list)"
mapfile -t templates < <(printf '%s\n' "$listing" | awk 'NF { print $1 }')
if [ "${#templates[@]}" -eq 0 ]; then
  echo "phi new --list gave no templates." >&2
  exit 1
fi

for template in "${templates[@]}"; do
  echo "== $template"
  project="$work/$template/game"
  "$phi" new "$project" --template "$template"
  "$phi" types --check "$project"
  (
    cd "$project"
    # The SDK under test can have a version that npm does not have yet.
    node -e '
      const fs = require("node:fs");
      const package = require("./package.json");
      delete package.dependencies["phi-engine"];
      fs.writeFileSync("package.json", JSON.stringify(package, null, 2) + "\n");
    '
    yarn install --frozen-lockfile
    yarn add --silent --offline "phi-engine@file:${package[0]}"
    yarn format:check
    # `prettier --check .` passes when it skips a file, so make sure that it checks each scene.
    scenes=(scenes/*.scn)
    if [ "${#scenes[@]}" -eq 0 ]; then
      echo "The $template project has no .scn scene file." >&2
      exit 1
    fi
    for scene in "${scenes[@]}"; do
      info="$(yarn --silent prettier --file-info "$scene")"
      if ! node -e 'const info = JSON.parse(process.argv[1]);
        process.exit(!info.ignored && info.inferredParser === "json" ? 0 : 1);' "$info"; then
        echo "Prettier does not check $scene of the $template project as JSON: $info" >&2
        exit 1
      fi
    done
    yarn typecheck
    yarn lint
  )
  # The trailing slash keeps a work folder whose name starts with the repository path apart.
  # grep gives 1 for no match and 2 for an error, and an error must also fail.
  found=0
  grep -rlF --exclude-dir=node_modules "$repository/" "$project" || found=$?
  case "$found" in
    0)
      echo "The $template project contains a path to the repository." >&2
      exit 1
      ;;
    1) ;;
    *)
      echo "Could not search the $template project for a repository path." >&2
      exit 1
      ;;
  esac
  "$phi" run "$project" --screenshot "$work/$template.png" --frames 60

  moved="$work/$template/moved"
  mv "$project" "$moved"
  "$phi" run "$moved" --screenshot "$work/$template-moved.png" --frames 60
done
