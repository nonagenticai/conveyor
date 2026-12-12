#!/usr/bin/env bash
# @verify=COACH.21 — the five-failure fix's suites exist and none of their tests is `#[ignore]`d.
#
# S06d-I3 records that the first full workspace run found exactly five failures and that the fixes
# were re-run per affected binary rather than as a whole workspace. The slice plan §5 names the
# five evidence suites below but not the individual failing test symbols, so this check binds what
# the record actually names: each fixed suite is present, carries at least one test, and none of
# its tests is ignored. The whole-workspace run itself is deliberately NOT executed here — a test
# that runs the suite it is proving is circular; the DoD carries the `Recorded run:` citation from
# the lane's CI.
#
# Verify: `bash scripts/ci/tests/test_coach_workspace.sh`

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"

# The five suites the S06d five-failure fix touched and re-ran green (plan §5 / S06d evidence).
suites=(
  "crates/api/tests/channel_inbound.rs"
  "crates/api/tests/channel_policy.rs"
  "crates/api/tests/externals_declared.rs"
  "crates/api/tests/kata_role.rs"
  "apps/server/tests/interaction_dispatch.rs"
)

fail=0
for suite in "${suites[@]}"; do
  path="$root/$suite"
  if [[ ! -f "$path" ]]; then
    echo "MISSING   $suite" >&2
    fail=1
    continue
  fi
  tests="$(grep -cE '#\[(tokio::)?(test|sqlx::test)' "$path" || true)"
  if [[ "$tests" -eq 0 ]]; then
    echo "NO TESTS  $suite" >&2
    fail=1
    continue
  fi
  ignored="$(grep -c '#\[ignore' "$path" || true)"
  if [[ "$ignored" -ne 0 ]]; then
    echo "IGNORED   $suite ($ignored ignored test(s))" >&2
    fail=1
    continue
  fi
  echo "ok        $suite ($tests test(s), none ignored)"
done

if [[ "$fail" -ne 0 ]]; then
  echo "COACH.21: the five-failure fix's suites are not all present and live" >&2
  exit 1
fi

echo "COACH.21: the five fixed suites exist and none of their tests is #[ignore]d"
