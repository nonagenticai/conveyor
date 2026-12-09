#!/usr/bin/env bash
# verify_review.sh [snapshot-dir] — the R1/R2 acceptance for conveyor#1943 over a reviewed pack.
#
# R1: the three rows whose finding carries a recorded v1-ledger resolution
#     (v1-p82-5, v1-p83-1, v1-p83-5; resolved_by fa0ba44ac) are terminal and carry a resolution.
# R2: no open issue row is overdue at the review day, and every open row carries a review date
#     after it.
#
# The default snapshot is docs/design/data (the publish worktree's output); pass another
# directory holding msp.json to check a fetched pack.
set -euo pipefail
snap="${1:-docs/design/data}"
python3 -I - "$snap" <<'PY'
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
        problems.append(f"R1 {code}: the row is absent from the pack")
        continue
    if str(row.get("status")) == "open":
        problems.append(f"R1 {code}: still open")
    if not str(row.get("resolution") or "").strip():
        problems.append(f"R1 {code}: no resolution recorded")
    elif "fa0ba44ac" not in str(row.get("resolution")):
        problems.append(f"R1 {code}: the resolution does not cite fa0ba44ac")

open_rows = [r for r in rows if str(r.get("status")) == "open"]
for row in open_rows:
    label = str(row.get("code") or row.get("id"))
    reviewed = as_date(row.get("review_at"))
    if reviewed is None:
        problems.append(f"R2 {label}: no review date")
    elif reviewed <= review_day:
        problems.append(f"R2 {label}: review_at {reviewed} is not after {review_day}")

print(
    f"verify_review: {len(rows)} issue rows, {len(open_rows)} open; "
    f"{len(closable)} evidence-resolved rows checked"
)
if problems:
    for problem in problems:
        print(f"FAIL {problem}", file=sys.stderr)
    raise SystemExit(1)
print("verify_review: PASS — R1 closed on evidence; R2 no overdue open row")
PY
