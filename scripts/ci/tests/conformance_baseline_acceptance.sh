#!/usr/bin/env bash
# Conformance-baseline acceptance — the 2026-12-25 remediation owner act (conveyor#3731).
#
# @verify=BASELINE.ACCEPT.1 the accepted baseline names the owner, the decision and the measured snapshot; the blocker record is absent
# @verify=BASELINE.ACCEPT.2 the strict conformance gate self-test passes with an accepted baseline
#
# The accepted document is produced only by
#   python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --strict --fail-on P0,P1 \
#     --accept-baseline --baseline docs/evidence/conformance-baseline.json --accepted-by ... \
#     --approver ... --acceptance-ref ... --delegation-ref ...
# over the base-pinned design-pack snapshot (manifest sha256 777e361e…, snapshot e4cf308a…).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  return 1
}

# ---------------------------------------------------------------- BASELINE.ACCEPT.1
if runs BASELINE.ACCEPT.1; then
  if python3 -I - <<'PY'
import json
import sys
from pathlib import Path

baseline_path = Path("docs/evidence/conformance-baseline.json")
blocker_path = Path("docs/evidence/conformance-baseline-blocker.json")
problems = []
if not baseline_path.is_file():
    print("missing docs/evidence/conformance-baseline.json", file=sys.stderr)
    sys.exit(1)
doc = json.loads(baseline_path.read_text(encoding="utf-8"))
for field in ("accepted_at", "accepted_by", "approver", "acceptance_ref", "delegation_ref"):
    if not str(doc.get(field) or "").strip():
        problems.append(f"header is missing {field}")
if doc.get("status") == "proposed":
    problems.append("baseline is a proposal, not an acceptance")
snapshot = doc.get("snapshot") or {}
expected_snapshot = {
    "git_sha": "e4cf308a0d36703257601af4cb2479f18fb95129",
    "generated_at": "2026-12-24T15:24:35.500425+00:00",
    "manifest_sha256": "777e361e25e2e02db10e26822ac1cd3207140f059c1858ba2d6bcc550e4b1820",
    "outputs": 2220,
}
for field, want in expected_snapshot.items():
    got = snapshot.get(field)
    if str(got) != str(want):
        problems.append(f"snapshot.{field} is {got!r}, expected {want!r}")
entries = doc.get("entries")
if not isinstance(entries, list) or not entries:
    problems.append("entries is not a non-empty list")
else:
    severe = [e for e in entries if e.get("severity") in {"P0", "P1"}]
    dispositions = {"rework", "fold", "waiver", "correct-the-claim", "unprovable"}
    for entry in entries:
        name = f"{entry.get('rule')} {entry.get('subject')}"
        if not str(entry.get("owner") or "").strip():
            problems.append(f"entry has no owner: {name}")
        if entry.get("disposition") not in dispositions:
            problems.append(f"entry has an invalid disposition: {name}")
        if not str(entry.get("expires") or "").strip():
            problems.append(f"entry has no expiry: {name}")
    p0 = sum(1 for e in severe if e.get("severity") == "P0")
    p1 = sum(1 for e in severe if e.get("severity") == "P1")
    if (p0, p1) != (4, 45):
        problems.append(f"severe entries are {p0} P0/{p1} P1, expected 4 P0/45 P1")
if blocker_path.exists():
    problems.append("docs/evidence/conformance-baseline-blocker.json still exists")
if problems:
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1)
PY
  then ok "BASELINE.ACCEPT.1"; else bad "BASELINE.ACCEPT.1"; fi
fi

# ---------------------------------------------------------------- BASELINE.ACCEPT.2
if runs BASELINE.ACCEPT.2; then
  out=""
  if out=$(bash scripts/ci/conformance-gate.sh --self-test 2>&1) &&
    printf '%s' "$out" | grep -q 'conformance gate self-test: OK'; then
    ok "BASELINE.ACCEPT.2"
  else
    printf '%s\n' "$out" | tail -20 >&2
    bad "BASELINE.ACCEPT.2"
  fi
fi

[ "$fail" -eq 0 ] && echo "ok: all"
exit "$fail"
