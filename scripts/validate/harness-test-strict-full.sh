#!/usr/bin/env bash
set -euo pipefail

if (( $# != 0 )); then
  echo 'validation: omit --scope full to select explicit tools/*.test.mjs paths' >&2
  exit 2
fi

export HARNESS_REQUIRE_COMPILERS=1
exec "$(dirname "${BASH_SOURCE[0]}")/harness-test-full.sh"
