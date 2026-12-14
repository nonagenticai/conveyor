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

[ "$fail" -eq 0 ] || exit 1
echo "ci_aggregate: OK"
