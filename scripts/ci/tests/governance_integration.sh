#!/usr/bin/env bash
# conveyor#3118 — architecture governance baseline harness (P-BA-06; Table B #4/#5).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/governance_integration.sh GOV.1
#   bash scripts/ci/tests/governance_integration.sh GOV.2
#   bash scripts/ci/tests/governance_integration.sh GOV.3
#   bash scripts/ci/tests/governance_integration.sh GOV.4
# Reads committed files only: no network, no clock, no database.
#
# @verify=GOV.1  Board charter (membership, triggers, decision limits) and Design Board hand-off
#                  are authored in C-19/C-02/C-U3 and grounded in the recorded Board row.
# @verify=GOV.2  six compliance categories map to the review level and the waiver approval /
#                  reassessment / PDCA cycle is authored in C-19/C-02.
# @verify=GOV.3  the full contract chain SoAW → delivery contract → Statement of Intent → Request
#                  for Architecture Work is wired in C-19/C-02/C-U3.
# @verify=GOV.4  architecture governance and risk management are integrated in the governance &
#                  compliance capability (#2983).
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

DOC="docs/plans/architecture/preliminary/governance-baseline.md"
MIGRATION="migrations/0054_architecture.sql"
DOMAIN="crates/domain/src/architecture.rs"
ACTIONS="crates/actions/src/architecture.rs"
STORE="crates/store/src/architecture.rs"
BOARD_EVIDENCE="docs/evidence/audit-2904/t4-board-decide.out"
COMPLIANCE_ACTIONS="crates/actions/src/compliance.rs"
ACTIONS_REGISTRY="docs/design/data/actions.json"

scenario="${1:-}"
fail=0

check_gov1() {
  [ -f "$DOC" ] || { echo "FAIL: GOV.1 the governance baseline document is missing: $DOC"; fail=1; return 0; }
  if ! python3 -I - "$DOC" "$MIGRATION" "$ACTIONS" "$BOARD_EVIDENCE" <<'PY'
import sys
doc = open(sys.argv[1], encoding="utf-8").read()
migration = open(sys.argv[2], encoding="utf-8").read()
actions = open(sys.argv[3], encoding="utf-8").read()
evidence = open(sys.argv[4], encoding="utf-8").read()
low = doc.lower()
errors = []

# The charter fields are authored.
for field in ("membership", "triggers", "decision limits", "commissioning authority", "quorum"):
    if field not in low:
        errors.append(f"charter field {field!r} not authored")
# The Charter is grounded in the recorded live Board row.
for needle in ("conveyor-architecture-board", "architecture_board"):
    if needle not in doc:
        errors.append(f"recorded Board identifier {needle!r} not cited")
if "conveyor-architecture-board" not in evidence:
    errors.append("the recorded Board evidence does not carry conveyor-architecture-board")
# The schema admits the Board and Design Board kinds; the actions exist.
for kind in ("architecture_board", "design_board"):
    if f"'{kind}'" not in migration:
        errors.append(f"governance_body kind {kind!r} missing from the schema")
for action in ("architecture.board_open", "architecture.board_decide"):
    if action not in actions:
        errors.append(f"action {action} missing from crates/actions/src/architecture.rs")
# The Design Board hand-off is authored (and its absence recorded, not concealed).
if "design board" not in low or "hand-off" not in low:
    errors.append("the Design Board hand-off is not authored")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: GOV.1 Board charter and Design Board hand-off authored and grounded in the recorded Board row")
PY
  then fail=1; fi
}

check_gov2() {
  [ -f "$DOC" ] || { echo "FAIL: GOV.2 the governance baseline document is missing: $DOC"; fail=1; return 0; }
  if ! python3 -I - "$DOC" "$MIGRATION" "$DOMAIN" "$ACTIONS" "$STORE" <<'PY'
import re, sys
doc = open(sys.argv[1], encoding="utf-8").read()
migration = open(sys.argv[2], encoding="utf-8").read()
domain = open(sys.argv[3], encoding="utf-8").read()
actions = open(sys.argv[4], encoding="utf-8").read()
store = open(sys.argv[5], encoding="utf-8").read()
low = doc.lower()
errors = []

# The six categories are mapped to the six review levels in the document.
for category in ("Irrelevant", "Consistent", "Compliant", "Conformant", "Fully Conformant", "Non-conformant"):
    if category not in doc:
        errors.append(f"compliance category {category!r} not authored")
m = re.search(r"COMPLIANCE_LEVELS[^=]*=\s*\[(.*?)\];", domain, re.S)
levels = re.findall(r'"([a-z_]+)"', m.group(1)) if m else []
if len(levels) != 6:
    errors.append(f"domain COMPLIANCE_LEVELS has {len(levels)} codes, expected 6")
for level in levels:
    if f"`{level}`" not in doc:
        errors.append(f"review level `{level}` not mapped in the document")
    if f"'{level}'" not in migration:
        errors.append(f"review level '{level}' missing from the schema CHECK")

# Waiver fields and the approval/reassessment actions are authored and present.
for field in ("owner_user_id", "reason", "cost_impact", "risk_impact", "reassessment_at"):
    if field not in migration:
        errors.append(f"waiver field {field} missing from the schema")
    if field not in doc:
        errors.append(f"waiver field {field} not authored")
for action in ("architecture.reviews_waive", "architecture.waivers_renew", "architecture.waivers_close"):
    if action not in actions:
        errors.append(f"action {action} missing")

# The PDCA cycle is authored.
for step in ("Plan", "Do", "Check", "Act"):
    if not re.search(rf"\*\*{step}\*\*", doc):
        errors.append(f"PDCA step {step} not authored")

# The Phase-G gate enforces the waiver/level relationship.
if "assert_phase_g_tx" not in store or "active_waiver_for_review_tx" not in store:
    errors.append("the Phase-G waiver enforcement is missing from the store")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: GOV.2 six compliance categories mapped to the review level and the waiver/PDCA cycle authored")
PY
  then fail=1; fi
}

check_gov3() {
  [ -f "$DOC" ] || { echo "FAIL: GOV.3 the governance baseline document is missing: $DOC"; fail=1; return 0; }
  if ! python3 -I - "$DOC" "$MIGRATION" "$DOMAIN" "$ACTIONS" "$STORE" <<'PY'
import re, sys
doc = open(sys.argv[1], encoding="utf-8").read()
migration = open(sys.argv[2], encoding="utf-8").read()
domain = open(sys.argv[3], encoding="utf-8").read()
actions = open(sys.argv[4], encoding="utf-8").read()
store = open(sys.argv[5], encoding="utf-8").read()
low = doc.lower()
errors = []

m = re.search(r"CONTRACT_KINDS[^=]*=\s*\[(.*?)\];", domain, re.S)
kinds = re.findall(r'"([a-z_]+)"', m.group(1)) if m else []
if len(kinds) != 4:
    errors.append(f"domain CONTRACT_KINDS has {len(kinds)} kinds, expected 4")
for kind in kinds:
    if f"`{kind}`" not in doc:
        errors.append(f"contract kind `{kind}` not authored in the chain")
    if f"'{kind}'" not in migration:
        errors.append(f"contract kind '{kind}' missing from the schema CHECK")
    if f'"{kind}"' not in domain:
        errors.append(f"contract kind '{kind}' missing from the domain vocabulary")

for action in ("architecture.contracts_request", "architecture.contracts_approve", "architecture.contracts_supersede"):
    if action not in actions:
        errors.append(f"action {action} missing")

# The chain order and the phase mapping are authored.
for phrase in ("statement of architecture work", "delivery contract", "statement of intent",
               "request for architecture work", "phase a", "phase f", "phase h"):
    if phrase not in low:
        errors.append(f"chain reference {phrase!r} not authored")
if "contract_kinds" not in store and "contract_kinds" not in doc:
    errors.append("the phases_advance contract_kinds link is not named")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: GOV.3 the full contract chain (SoAW -> delivery contract -> Statement of Intent -> Request for Architecture Work) is wired")
PY
  then fail=1; fi
}

check_gov4() {
  [ -f "$DOC" ] || { echo "FAIL: GOV.4 the governance baseline document is missing: $DOC"; fail=1; return 0; }
  if ! python3 -I - "$DOC" "$COMPLIANCE_ACTIONS" "$ACTIONS_REGISTRY" <<'PY'
import json, sys
doc = open(sys.argv[1], encoding="utf-8").read()
compliance = open(sys.argv[2], encoding="utf-8").read()
registry = json.load(open(sys.argv[3], encoding="utf-8"))
low = doc.lower()
errors = []

# The compliance action family is the one named.
if "crates/actions/src/compliance.rs" not in doc:
    errors.append("the compliance action module is not named")
if "crates/store/src/compliance.rs" not in doc:
    errors.append("the compliance store module is not named")
for action in ("compliance.obligations", "compliance.controls", "compliance.findings", "compliance.exceptions"):
    if action not in compliance:
        errors.append(f"compliance action family {action} missing from crates/actions/src/compliance.rs")

# Governance and risk are named and present in the registry.
items = registry if isinstance(registry, list) else registry.get("actions", registry.get("items", []))
names = {x.get("name") if isinstance(x, dict) else str(x) for x in items}
for action in ("governance.bodies_update", "governance.dashboard", "risks.dashboard", "pi_risks.create"):
    if action not in names:
        errors.append(f"action {action} missing from docs/design/data/actions.json")
    if action.split(".")[0] not in low:
        errors.append(f"action family {action} not named in the integration section")

for phrase in ("governance & compliance capability", "risk"):
    if phrase not in low:
        errors.append(f"integration phrase {phrase!r} not authored")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: GOV.4 architecture governance and risk management integrated in the governance & compliance capability")
PY
  then fail=1; fi
}

case "$scenario" in
  GOV.1) check_gov1 ;;
  GOV.2) check_gov2 ;;
  GOV.3) check_gov3 ;;
  GOV.4) check_gov4 ;;
  *) echo "usage: bash scripts/ci/tests/governance_integration.sh GOV.1|GOV.2|GOV.3|GOV.4" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "governance_integration: FAIL" >&2
  exit 1
fi
