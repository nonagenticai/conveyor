#!/usr/bin/env bash
# The risk register's review renewal (conveyor#1980).
#
# @verify=RISKREV.1 — an open risk row whose review falls inside the 14-day look-ahead
#                    (review_at 2026-12-11 with today 2026-12-09) is selected and renewed to the
#                    horizon, and the write carries the version it read.
# @verify=RISKREV.2 — a row outside the window (2027-01-31), a terminal row (mitigated,
#                    2026-12-01) and an undated row are not selected and receive no write.
# @verify=RISKREV.3 — the write is version-guarded (--if-match of the version it read) and
#                    receipted with before.review_at, patch.review_at and read_back_version; a
#                    refused update is recorded as outcome "refused" with its error and leaves
#                    the row unchanged.
# @verify=RISKREV.4 — at the simulated 2026-12-12 the register gate (`check_risks` from
#                    scripts/check-registers.py) reports no risk_review_overdue for the renewed
#                    rows, and an unrenewed row due 2026-12-12 is flagged from 2026-12-13 — the
#                    first day it crosses (check_risks flags review_at < today).
# @verify=RISKREV.5 — the live half: the 105 open risks inside the window are renewed through
#                    the operator transport and the evidence file names each row, version and
#                    date. This tag binds the live evidence named in the issue; the test half
#                    above proves the rules the live run executes.
#
# Usage: bash scripts/ci/tests/risk_review_renewal.sh
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# RISKREV.1–3 — selection, the version-guarded evidence write, and the refused-write path.
"$py" -I scripts/complete-risk-register.py --self-test

# RISKREV.4 — the renewed rows are clean at the simulated review day, and the gate still flags
# an unrenewed row once it crosses.
"$py" -I - <<'PY'
import datetime
import importlib.util
import pathlib
import sys

root = pathlib.Path.cwd()


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


complete = load("complete_risk_register", root / "scripts" / "complete-risk-register.py")
checker = load("check_registers", root / "scripts" / "check-registers.py")

today = datetime.date(2026, 12, 9)
horizon = today + datetime.timedelta(days=complete.HORIZON_DAYS)
simulated = datetime.date(2026, 12, 12)


def row(rid, code, reviewed, status="open"):
    return {
        "id": rid,
        "kind": "risk",
        "code": code,
        "title": code,
        "status": status,
        "probability": "H",
        "impact": 4,
        "owner_job_id": "j-pm",
        "review_at": reviewed,
        "links": {"cards": ["c1"], "requirements": [], "decisions": []},
    }


def overdue(findings):
    return [f["subject"] for f in findings if f["check"] == "risk_review_overdue"]


problems = []

fixture = [
    row("r1", "R-REN", "2026-12-11"),
    row("r2", "R-FAR", "2027-01-31"),
    row("r3", "R-CLOSED", "2026-12-01", status="mitigated"),
]
selected = complete.renewal_plan(fixture, today, complete.RENEWAL_LOOKAHEAD_DAYS)
if [r["code"] for r in selected] != ["R-REN"]:
    problems.append(f"RISKREV.1 the look-ahead selected {[r['code'] for r in selected]}")
if complete.RENEWAL_LOOKAHEAD_DAYS != 14:
    problems.append("RISKREV.1 the look-ahead window is not 14 days")

renewed = [row("r1", "R-REN", horizon.isoformat()), row("r4", "R-REN2", "2027-06-07")]
flagged = overdue(checker.check_risks(renewed, simulated))
if flagged:
    problems.append(f"RISKREV.4 renewed rows overdue at {simulated}: {flagged}")

control = row("r5", "R-CONTROL", "2026-12-12")
on_due_day = overdue(checker.check_risks([control], simulated))
if on_due_day:
    problems.append(f"RISKREV.4 a row due today is flagged early: {on_due_day}")
from_crossing = overdue(checker.check_risks([control], simulated + datetime.timedelta(days=1)))
if from_crossing != ["R-CONTROL"]:
    problems.append(
        f"RISKREV.4 the unrenewed 2026-12-12 row is not flagged from 2026-12-13: {from_crossing}"
    )

if problems:
    for problem in problems:
        print(f"FAIL {problem}", file=sys.stderr)
    raise SystemExit(1)
print(
    f"risk_review_renewal: {len(renewed)} renewed rows clean at {simulated}; "
    "the unrenewed 2026-12-12 row is flagged from 2026-12-13"
)
PY

echo "risk_review_renewal: RISKREV.1-RISKREV.4 PASS"
