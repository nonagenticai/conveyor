#!/usr/bin/env bash
# @verify=ci-policy.report.producer.1 two failed steps are both named and the reporter exits 0
# @verify=ci-policy.report.producer.2 an all-clean step set writes verdict pass with no findings
#
# The policy job carries nine gates as steps in one job. `ci_report.py` turns their outcomes into a
# single `conveyor.ci-report/1` record so the `checks` aggregate can name every failing gate.
# These cases drive it under the CI interpreter: the reporter must NAME every failed step, must
# record verdict `findings`, and must never add a failure of its own (the failing step already
# reddened the job) — so it exits 0 after writing the report. Only an unwritable report is exit 2.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! command -v uv >/dev/null 2>&1; then
  echo "ci_report: skipped (uv absent)"
  exit 0
fi

report() {
  PYTHONPATH=scripts/ci uv run --no-project --python 3.14.10 \
    python scripts/ci/ci_report.py "$@"
}

fail=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# ci-policy.report.producer.1 — two failed steps: both named, verdict findings, exit 0.
out="$(report --check policy --report "$tmp/findings.json" \
  --step lint_registry=failure --step dco=failure --step lint_tranche=success)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] \
  || { echo "FAIL: the reporter must exit 0 after writing a report (got $rc)"; fail=1; }
grep -q 'lint_registry' <<<"$out" \
  || { echo "FAIL: lint_registry is not named"; fail=1; }
grep -q 'dco' <<<"$out" \
  || { echo "FAIL: dco is not named"; fail=1; }
python3 -I - "$tmp/findings.json" <<'PY' || fail=1
import json, sys
rec = json.load(open(sys.argv[1]))
checks = {f["check"] for f in rec["findings"]}
assert rec["schema"] == "conveyor.ci-report/1", rec["schema"]
assert rec["check"] == "policy", rec["check"]
assert rec["verdict"] == "findings", rec["verdict"]
assert checks == {"lint_registry", "dco"}, checks
PY

# ci-policy.report.producer.2 — every step clean (success/skipped/cancelled): verdict pass.
report --check policy --report "$tmp/pass.json" \
  --step lint_registry=success --step dco=skipped --step lint_tranche=cancelled >/dev/null
python3 -I - "$tmp/pass.json" <<'PY' || fail=1
import json, sys
rec = json.load(open(sys.argv[1]))
assert rec["schema"] == "conveyor.ci-report/1", rec["schema"]
assert rec["verdict"] == "pass", rec["verdict"]
assert rec["findings"] == [], rec["findings"]
PY

[ "$fail" -eq 0 ] || exit 1
echo "ci_report: OK"
