#!/usr/bin/env bash
# Runs phi from this repository, for the web test builds.
#
# With no PHI_CLI_FEATURES, phi compiles the engine from this source in each web build, so an
# old crates/phi_cli/web-engine folder cannot get into a local run. CI sets
# PHI_CLI_FEATURES=prebuilt-web-engine after it writes the engine files of the same commit to
# that folder, so that each web build does not make the same engine files again.
#
# Usage: scripts/phi.sh <phi arguments>
set -euo pipefail

exec cargo run --locked -q -p phi_cli ${PHI_CLI_FEATURES:+--features "$PHI_CLI_FEATURES"} -- "$@"
