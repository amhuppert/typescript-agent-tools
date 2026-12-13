#!/usr/bin/env bash
set -euo pipefail

# An ordinary pass may include skips, so never select from the last pass.
if (( $# == 0 )); then
  echo 'validation: supply explicit tools/*.test.mjs paths or use --scope full for the entire strict harness' >&2
  exit 2
fi

export HARNESS_REQUIRE_COMPILERS=1
exec "$(dirname "${BASH_SOURCE[0]}")/harness-test-changed.sh" "$@"
