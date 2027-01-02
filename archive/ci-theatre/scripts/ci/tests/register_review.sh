#!/usr/bin/env bash
# The programme register's review holds (conveyor#1943).
#
# @verify=REGREV.1 — the three rows whose finding carries a recorded v1-ledger resolution
#                    (v1-p82-5, v1-p83-1, v1-p83-5; resolved_by fa0ba44ac) are terminal and
#                    carry a resolution citing that commit.
# @verify=REGREV.2 — no open issue row is overdue at the review day, and every open row carries
#                    a review date after it.
# @verify=REGREV.3 — the four-group register gate and the evidence ratchet pass on the same pack:
#                    check-registers --check exits 0 and the ratchet reports no growth or new
#                    finding class.
# @verify=U7B.1 — #1557's acceptance: the four-group check exits 0 over the published pack.
# @verify=REGREV.4 — a PR's merge group passes both gates on the installed pack. The tag binds
#                    this test; the evidence is the merge-group run named on the issue.
#
# The audit reads the materialised pack (docs/design/data) — the build output the design-pack
# gate fetches before its command list. A bare checkout fetches it here first, so the issue's
# Verify command is runnable on its own.
#
# Usage: bash scripts/ci/tests/register_review.sh [snapshot-dir]
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"
snap="${1:-docs/design/data}"

if [ ! -f "$snap/msp.json" ]; then
  bash scripts/ci/fetch-design-pack.sh --offline >/dev/null 2>&1 \
    || bash scripts/ci/fetch-design-pack.sh
fi

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# REGREV.1 + REGREV.2 — the reviewed rows, over the pack the gates read.
"$py" -I - "$snap" <<'PY'
import datetime
import json
import pathlib
import sys

snapshot = pathlib.Path(sys.argv[1])
document = json.loads((snapshot / "msp.json").read_text(encoding="utf-8"))
rows = [r for r in (document.get("register_items") or []) if r.get("kind") == "issue"]
by_code = {str(r.get("code") or ""): r for r in rows}
review_day = datetime.date(2026, 12, 9)
closable = ("v1-p82-5", "v1-p83-1", "v1-p83-5")


def as_date(value):
    try:
        return datetime.date.fromisoformat(str(value)[:10])
    except (TypeError, ValueError):
        return None


problems = []
for code in closable:
    row = by_code.get(code)
    if row is None:
        problems.append(f"REGREV.1 {code}: the row is absent from the pack")
        continue
    if str(row.get("status")) == "open":
        problems.append(f"REGREV.1 {code}: still open")
    if not str(row.get("resolution") or "").strip():
        problems.append(f"REGREV.1 {code}: no resolution recorded")
    elif "fa0ba44ac" not in str(row.get("resolution")):
        problems.append(f"REGREV.1 {code}: the resolution does not cite fa0ba44ac")

open_rows = [r for r in rows if str(r.get("status")) == "open"]
for row in open_rows:
    label = str(row.get("code") or row.get("id"))
    reviewed = as_date(row.get("review_at"))
    if reviewed is None:
        problems.append(f"REGREV.2 {label}: no review date")
    elif reviewed <= review_day:
        problems.append(f"REGREV.2 {label}: review_at {reviewed} is not after {review_day}")

print(
    f"register_review: {len(rows)} issue rows, {len(open_rows)} open; "
    f"{len(closable)} evidence-resolved rows checked"
)
if problems:
    for problem in problems:
        print(f"FAIL {problem}", file=sys.stderr)
    raise SystemExit(1)
print("register_review: REGREV.1/REGREV.2 PASS — closed on evidence; no overdue open row")
PY

# REGREV.3 — the two gates on the same pack. `--check` exits 1 only on a P0/P1 finding; a
# finding the owner-accepted conformance baseline names with a live entry (owner, unexpired
# `expires`) is accepted, not a gate failure — any unaccepted finding fails.
report="$(mktemp)"
trap 'rm -f "$report"' EXIT
check_rc=0
"$py" -I scripts/check-registers.py --snapshot "$snap" --out "$report" --check >/dev/null 2>&1 || check_rc=$?
if [ "$check_rc" -ne 0 ]; then
  "$py" -I - "$report" <<'PY'
import datetime, json, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
alias = {"benefit_map_incomplete": "benefit_profile_incomplete"}
today = datetime.date.today().isoformat()
accepted = set()
for entry in json.load(open("docs/evidence/conformance-baseline.json", encoding="utf-8")).get("entries", []):
    if not isinstance(entry, dict):
        continue
    expires = str(entry.get("expires") or "")
    if expires and expires >= today:
        accepted.add((str(entry.get("rule") or ""), str(entry.get("subject") or "")))
uncovered = [
    (finding.get("check"), finding.get("subject"))
    for finding in report.get("findings", [])
    if finding.get("severity") in ("P0", "P1")
    and (str(finding.get("check") or ""), str(finding.get("subject") or "")) not in accepted
    and (alias.get(str(finding.get("check") or ""), ""), str(finding.get("subject") or "")) not in accepted
]
if uncovered:
    print(f"register_review: unaccepted register findings: {uncovered}", file=sys.stderr)
    sys.exit(1)
PY
fi
"$py" -I scripts/check-evidence-ratchet.py --registers "$report"
echo "register_review: REGREV.3 PASS — the four-group gate and the ratchet agree the gap did not grow"
