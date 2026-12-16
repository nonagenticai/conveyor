#!/usr/bin/env bash
# @verify=ci-policy.report.1 two failing reports are named in one message and the aggregate exits 1
# @verify=ci-policy.report.2 a declared gate with no report (or an unreadable one) is an instrument failure, exit 2
#
# The aggregate reads the `conveyor.ci-report/1` records every gate writes and names every failing
# gate in one place, so `checks` reds with the gates listed instead of one log at a time. These
# cases drive it with fixtures: the exit code and the named lines are the point, so an aggregate
# that swallowed a finding (exited 0) or a missing report (exited 0/1) fails here.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fx=scripts/ci/tests/fixtures/ci_aggregate
agg() { python3 -I scripts/ci/ci_aggregate.py "$@"; }
fail=0

# ci-policy.report.1 — two findings, each named with its check, exit 1.
out="$(agg --declared lint,dco --report "$fx/findings-lint.json" --report "$fx/findings-dco.json")" && rc=0 || rc=$?
[ "$rc" -eq 1 ] || { echo "FAIL: two findings must exit 1 (got $rc)"; fail=1; }
grep -q 'lint: actionlint: .*actionlint-clean' <<<"$out" \
  || { echo "FAIL: the lint finding is not named"; fail=1; }
grep -q 'dco: dco: .*Signed-off-by' <<<"$out" \
  || { echo "FAIL: the dco finding is not named"; fail=1; }

# ci-policy.report.2 — a declared gate left no report: an instrument failure naming it, exit 2.
out="$(agg --declared policy,web-gate --report "$fx/pass.json")" && rc=0 || rc=$?
[ "$rc" -eq 2 ] || { echo "FAIL: a missing declared report must exit 2 (got $rc)"; fail=1; }
grep -q 'web-gate: INSTRUMENT FAILURE' <<<"$out" \
  || { echo "FAIL: the missing gate is not named"; fail=1; }

# ci-policy.report.2 (unreadable input) — a report that cannot be parsed is exit 2, not a pass.
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
printf 'not json' > "$tmp/policy.json"
out="$(agg --declared policy --report "$tmp/policy.json")" && rc=0 || rc=$?
[ "$rc" -eq 2 ] || { echo "FAIL: an unreadable report must exit 2 (got $rc)"; fail=1; }
grep -q 'unreadable' <<<"$out" || { echo "FAIL: the unreadable report is not named"; fail=1; }

# A clean set exits 0 — the aggregate gates a defect, it does not always red.
agg --declared policy --report "$fx/pass.json" >/dev/null \
  || { echo "FAIL: an all-pass set must exit 0"; fail=1; }

# @verify=CISCRIPT.5
# A findings verdict with an empty or missing findings array is malformed, not a pass.
printf '{"schema":"conveyor.ci-report/1","check":"policy","verdict":"findings","findings":[]}' \
  > "$tmp/findings-empty.json"
out="$(agg --declared policy --report "$tmp/findings-empty.json")" && rc=0 || rc=$?
[ "$rc" -eq 2 ] || { echo "FAIL: empty findings must exit 2 (got $rc)"; fail=1; }
grep -q 'non-empty findings' <<<"$out" \
  || { echo "FAIL: the empty findings report is not named"; fail=1; }
grep -q 'all .* gate(s) pass' <<<"$out" \
  && { echo "FAIL: a malformed findings report must not read as pass"; fail=1; } || true
printf '{"schema":"conveyor.ci-report/1","check":"policy","verdict":"findings"}' \
  > "$tmp/findings-missing.json"
out="$(agg --declared policy --report "$tmp/findings-missing.json")" && rc=0 || rc=$?
[ "$rc" -eq 2 ] || { echo "FAIL: missing findings must exit 2 (got $rc)"; fail=1; }
printf '{"schema":"conveyor.ci-report/1","check":"policy","verdict":"findings","findings":["oops"]}' \
  > "$tmp/findings-shape.json"
out="$(agg --declared policy --report "$tmp/findings-shape.json")" && rc=0 || rc=$?
[ "$rc" -eq 2 ] || { echo "FAIL: a non-object finding must exit 2 (got $rc)"; fail=1; }
if [ "$fail" -eq 0 ]; then
  echo "ok: CISCRIPT.5 a findings verdict with empty, missing or malformed findings is an instrument failure"
fi

[ "$fail" -eq 0 ] || exit 1
echo "ci_aggregate: OK"
