#!/usr/bin/env bash
# The live half's two false reds are closed and the receipt records the measurement (issue #2411).
#
# @verify=RRI.3 — the live conformance view carries the tracked record inputs, so PLATFORM's
#   artefact standard passes on a snapshot that has no actions.json.
# @verify=RRI.5 — the demo-credit check passes on the live half because it counts only what the
#   credit action can credit, and PLATFORM's verdict is green.
#
# The snapshot and the live writes are operator-only; CI asserts the committed receipt and the
# two rules it rests on (the audit's demo filter and the verifier's matching filter).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I scripts/ci/tests/test_rework_register_inputs.py
python3 -I scripts/ci/tests/test_demo_credit_kind.py

M="docs/evidence/rework/live-inputs/2026-12-12-live-acceptance.json"
R="docs/evidence/rework/live-inputs/2026-12-12-live-acceptance.md"
[ -f "$M" ] || { echo "FAIL the measurement receipt is missing: $M" >&2; exit 1; }
[ -f "$R" ] || { echo "FAIL the measurement write-up is missing: $R" >&2; exit 1; }

python3 -I - "$M" <<'PY'
import json
import sys

measure = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(condition: bool, label: str) -> None:
    global ok
    print(("PASS " if condition else "FAIL ") + label)
    ok = ok and condition


show(measure.get("schema") == "live-acceptance/v1", "the receipt carries its schema")
show(measure.get("issue") == 2411, "the receipt names the unit")
show(measure["P1"]["before"]["register_packages"] == 40, "P1 the un-supplied register is 40 packages")
show(measure["P1"]["after"]["register_packages"] == 39, "P1 the supplied register is 39 packages")
show(measure["P1"]["before"]["msp_blueprint_open"] is True, "P1 the blueprint package was open")
show(measure["P1"]["after"]["msp_blueprint_open"] is False, "P1 the blueprint package clears")
show(
    measure["P1"]["cleared_key"]
    == "std-msp-blueprint-01a1d039-0d24-7d16-ae52-4841e96ccfac:PLATFORM",
    "P1 names the package that clears",
)
show(measure["P1"]["proof"]["result"] == "PASS", "P1 PLATFORM-artefact-standard passes live")
show("no deliverable in this tenant" in measure["P2"]["refusal"], "P2 records the live refusal")
show(measure["P2"]["after"]["result"] == "PASS", "P2 PLATFORM-demo-credits passes live")
show(
    measure["P2"]["verdict"] == {"verdict": "green", "checks": 10, "failures": 0},
    "P2 PLATFORM's live verdict is green",
)
sys.exit(0 if ok else 1)
PY

grep -Fq 'node.get("kind") != "deliverable"' scripts/audit-programme-conformance.py \
  || { echo "FAIL the audit's demo rule no longer filters deliverables" >&2; exit 1; }
grep -Fq 'node.get("kind") == "deliverable"' scripts/verify-project.py \
  || { echo "FAIL the verifier's demo check does not filter deliverables" >&2; exit 1; }

echo "rework_live_inputs_evidence: OK"
