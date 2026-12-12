#!/usr/bin/env bash
# #2356 acceptance: the two standards-coverage classes name exactly their recorded residuals.
#
# @verify=SC2356-P1  statement-of-intent residual set is exactly the 12 projects with no live contract row
# @verify=SC2356-P3  waiver residual set is exactly M2 and T20 (no live Phase-G review)
# @verify=SC2356-P5  the committed pack and register are current
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
fail=0

run_category() {
  local category="$1" expected="$2" out actual
  out="$(python3 scripts/generate-standards.py --check-category "$category" \
    --snapshot docs/design/data --outputs-dir docs/design/docs 2>&1)"
  actual="$(printf '%s\n' "$out" \
    | sed -nE "s/.*${category}-([a-z0-9-]+): no published .*/\1/p" | sort | tr '\n' ' ')"
  if [ "$actual" = "$expected" ]; then
    echo "PASS $category residual: $actual"
  else
    echo "FAIL $category residual: got [$actual] expected [$expected]"
    fail=1
  fi
}

run_category statement-of-intent "m2 s12 s14 s18 s20 s21 t12 t15 t20 t5 t6 t8 "
run_category waiver "m2 t20 "

if docs/design/scripts/publish-standards.sh --check >/dev/null 2>&1; then
  echo "PASS publish-standards --check"
else
  echo "FAIL publish-standards --check"
  fail=1
fi

exit "$fail"
