#!/usr/bin/env bash
# Acceptance rules several tranche-0 work packages share (conveyor#4590). Offline, seconds.
#
# Usage: bash scripts/ci/tests/shared_acceptance_rules.sh [SHACC.1|SHACC.3|SHACC.4|SHACC.5|all]
#
# @verify=SHACC.1 the output standard cannot claim or drop an excluded Large Solution concept
# @verify=SHACC.3 SPEC_V2 and the concept map agree on the exclusion
# @verify=SHACC.4 a role that owns two databases is refused
# @verify=SHACC.5 a login that can reach a second database is refused
#
# Every id runs one unittest class of scripts/ci/tests/test_shared_acceptance_rules.py.
# SHACC.2, SHACC.6, SHACC.7 and SHACC.8 are Rust tests in crates/actions/tests.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
only="${1:-all}"
case "$only" in
  all | SHACC.1 | SHACC.3 | SHACC.4 | SHACC.5) ;;
  *)
    echo "shared_acceptance_rules: unknown scenario $only" >&2
    exit 2
    ;;
esac

rc=0
scenario() { # <id> <unittest class>
  [ "$only" = all ] || [ "$only" = "$1" ] || return 0
  if python3 -I scripts/ci/tests/test_shared_acceptance_rules.py "$2"; then
    echo "ok: $1 $2"
  else
    echo "FAIL: $1 $2"
    rc=1
  fi
}

scenario SHACC.1 LargeSolutionStandard
scenario SHACC.3 LargeSolutionSpecification
scenario SHACC.4 LoginOwnsOneDatabase
scenario SHACC.5 LoginReachesOneDatabase
exit "$rc"
