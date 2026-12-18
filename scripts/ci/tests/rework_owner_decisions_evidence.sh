#!/usr/bin/env bash
# @verify=TD.1 @verify=TD.2 @verify=TD.3 — the nine owner-decided rework packages (#2487) close
# on the owner's recorded decisions: the tranche-14 `continue` review with its published
# tranche-review document and delegation ref, the two projects placed in tranche 14, and one
# approved ADR per project carrying the project_id.
#
# The live writes are operator-only; CI asserts the committed receipt, the six ADR sources and
# the seed register's own offline check, which together carry the row ids, the decisions and the
# zero-package measurement.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"

M="docs/evidence/rework/decisions/2026-12-15-owner-decisions.json"
R="docs/evidence/rework/decisions/2026-12-15-owner-decisions.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -s "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -s "$R" ] && pass "receipt present" || bad "receipt missing"
for h in '## Owner decisions' '## Writes' '## Measurement' '## Residual'; do
  grep -q "^$h\$" "$R" && pass "receipt carries '$h'" || bad "receipt lacks '$h'"
done

python3 -I - "$M" <<'PY' || fail=1
import json
import sys
from pathlib import Path

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


show(m.get("schema") == "conveyor-rework-owner-decisions/v1", "the measure names its schema")
tr = m.get("tranche_review") or {}
show(tr.get("decision") == "continue", "TD.1 the tranche-14 review decision is continue")
show(tr.get("tranche_14_state") == "closed", "TD.1 tranche 14 is closed by the review")
show(tr.get("tranche_15_state") == "authorised", "TD.1 tranche 15 is authorised")
show(tr.get("tranche_15_authorisation_review_id") == tr.get("id"),
     "TD.1 tranche 15 names the review that authorised it")
show(tr.get("decided_by") == "conveyor-approver" and bool(tr.get("approval_id")),
     "TD.1 the review was decided by conveyor-approver under an approval")
show(bool(tr.get("document_id")) and bool(tr.get("delegation_ref")),
     "TD.1 the review names its published document and the standing-delegation ref")

pl = m.get("placements") or {}
for key in ("CODING-DRILL", "WEBSITE-PROSPECTS"):
    show(pl.get(key, {}).get("tranche") == 14, f"TD.2 {key} is placed in tranche 14")

packages = m.get("packages") or {}
before = packages.get("open_before") or []
show(len(before) == 9, "the pre-set is the nine open packages")
show(packages.get("open_after") == 0 and packages.get("register_packages_after") == 0,
     "TD.1/TD.2/TD.3 the fresh audit writes zero open rework packages")
show((packages.get("register_summary_after") or {}).get("open") == 0,
     "the register summary reports zero open packages")

records = m.get("decision_records") or []
show(len(records) == 6, "TD.3 six project decision records are recorded")
show(all(r.get("status") == "approved" and r.get("project_id") and r.get("adr_id") for r in records),
     "TD.3 every decision record is approved and names its project_id")
show(len({r.get("project") for r in records}) == 6 and len({r.get("project_id") for r in records}) == 6,
     "TD.3 the six records cover six distinct projects")
for r in records:
    src = Path(r.get("source", ""))
    text = src.read_text(encoding="utf-8") if src.is_file() else ""
    show(src.is_file() and r.get("project_id") in text
         and "## Alternatives considered" in text and "## Evidence" in text,
         f"TD.3 {r.get('adr_key')} exists in docs/decisions with its project id, alternatives and evidence")
pi = m.get("pi_record") or {}
show(bool(pi.get("pi_plan_document_id")) and bool(pi.get("pi_objectives_document_id"))
     and bool(pi.get("retro_cadence_id")) and bool(pi.get("lesson_id")),
     "the tranche-14 PI record (pi-plan, pi-objectives, retro cadence, lesson) is recorded")
sys.exit(0 if ok else 1)
PY

check="$(python3 -I scripts/seed-adr-register.py --check)"
printf '%s\n' "$check" | grep -q "ADR sources: 40 " || bad "the seed register is not the 40-source register"
printf '%s\n' "$check" | grep -q "rows: 103 (40 adr + 63 spec)" || bad "the seed register is not 103 rows (40 adr + 63 spec)"
printf '%s\n' "$check" | grep -q "check: OK" || bad "seed-adr-register --check is not OK"
[ "$fail" -eq 0 ] || exit 1

echo "ok: TD.1 tranche 14 reviewed continue, closed, authorising tranche 15"
echo "ok: TD.2 CODING-DRILL and WEBSITE-PROSPECTS placed in tranche 14"
echo "ok: TD.3 six approved project decision-record ADRs and the zero-gap register"
echo "rework owner decisions evidence: pass"
