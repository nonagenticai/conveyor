#!/usr/bin/env bash
# scenario_attest_main.sh — the scenarios of #4598 and of the producer in #4596, each run by its
# unittest class.
#
# @verify=ATMAIN.1 a test that ran and passed is recorded as executed
# @verify=ATMAIN.2 only the successful merge-queue run of the same commit is read
# @verify=ATMAIN.3 missing, expired or altered results write no record
# @verify=ATMAIN.4 a test that did not cleanly pass is not a pass
# @verify=ATMAIN.5 a test without a valid review entry is refused
# @verify=ATMAIN.6 every manifest is read and an unclear binding is refused
# @verify=ATMAIN.7 a row without a known evidence class stops the record
# @verify=ATMAIN.8 the workflow has read access only and runs only on main
# @verify=ATMAIN.9 an unproven scenario of a later closed issue fails the PR check
# @verify=ATMAIN.10 one id bound to two commands is refused
# @verify=ATMAIN.11 a pull request shows every changed review entry and fails when one is invalid
# @verify=ATMAIN.12 a row passes only when it names the live work package it proves
# @verify=ATMAIN.13 a test that skipped itself is not a pass
# @verify=ATMAIN.14 a test counts only while every helper file it uses has a valid entry
# @verify=ATMAIN.15 a branch from before this check is skipped and one that deletes it is refused
# @verify=ATMAIN.16 an issue without scenarios and an id with two texts are refused
# @verify=ATMAIN.17 every time limit fits inside the job and stops what a test started
# @verify=ATMAIN.18 a branch from before #4598 is judged on its one issue or told to merge main
# @verify=CIATT.5 every commit of a push gets its own record
# @verify=CIATT.6 a merge into a project branch is recorded from its own pull request
#
# Usage: bash scripts/ci/tests/scenario_attest_main.sh [<id>]
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.." || exit 1

ids=(ATMAIN.{1..18} CIATT.{5,6})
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
