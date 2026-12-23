#!/usr/bin/env bash
# Runs a download command with a time limit, and starts it one more time if it does not finish.
# A slow package mirror once made a download of about 20 seconds take 22 minutes (run
# 51116502165). Use it only for a command that a stop leaves in a safe state, such as a download.
#
# Usage: scripts/with-time-limit.sh <seconds> <command> [arguments]
set -euo pipefail

if [ "$#" -lt 2 ]; then
  echo "Usage: $0 <seconds> <command> [arguments]" >&2
  exit 2
fi
limit="$1"
shift
for try in 1 2; do
  if timeout "$limit" "$@"; then
    exit 0
  else
    status=$?
  fi
  echo "::warning::Try $try of 2 of '$*' stopped with status $status (time limit $limit s)."
done
echo "::error::'$*' did not finish in two tries of $limit s."
exit 1
