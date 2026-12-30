#!/usr/bin/env bash
# scenario_attest_main.sh — the scenarios of #4598, each run by its unittest class.
#
# @verify=ATMAIN.1 a test that ran and passed is recorded as executed
# @verify=ATMAIN.2 only the successful merge-queue run of the same commit is read
# @verify=ATMAIN.3 missing, expired or altered results write no record
# @verify=ATMAIN.4 a test that did not cleanly pass is not a pass
# @verify=ATMAIN.5 checks that only read files are refused
# @verify=ATMAIN.6 every manifest is read and an unclear binding is refused
# @verify=ATMAIN.7 a row without a known evidence class stops the record
# @verify=ATMAIN.8 the workflow has read access only and runs only on main
# @verify=ATMAIN.9 an unproven scenario of a later closed issue fails the PR check
# @verify=ATMAIN.10 one id bound to two commands is refused
# @verify=ATMAIN.11 a pull request shows every changed review entry and fails when one is invalid
# @verify=ATMAIN.12 a row names the live work package it proves, and a plan id is refused
#
# Usage: bash scripts/ci/tests/scenario_attest_main.sh [ATMAIN.<n>]
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.." || exit 1

ids=(ATMAIN.{1..12})
if [ $# -gt 0 ]; then
  case " ${ids[*]} " in
    *" $1 "*) ids=("$1") ;;
    *) echo "scenario_attest_main: unknown scenario: $1" >&2; exit 2 ;;
  esac
fi
fail=0
for id in "${ids[@]}"; do
  if out=$(python3 -I scripts/ci/tests/test_scenario_attest_main.py "${id/./_}" 2>&1); then
    echo "ok: $id"
  else
    echo "FAIL: $id"
    printf '%s\n' "$out"
    fail=1
  fi
done
exit "$fail"
