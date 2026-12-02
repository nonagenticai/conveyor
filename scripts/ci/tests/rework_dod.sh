#!/usr/bin/env bash
# #1231: a rework package's Definition of Done names the receipt it has or states open.
#
# The projection is `_delivery_artefacts` in the conformance audit. It takes the apply receipt
# (docs/evidence/rework-apply.json) as the only evidence it may state:
#   cleared -> met, with the clear named;
#   applied -> the card and time, still open (applied is not cleared);
#   neither -> "open — no receipt".
# A missing receipt is absence of evidence, never an empty cell and never an invented pass.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

python3 - <<'PY'
import importlib.util
from pathlib import Path

path = Path("scripts/audit-programme-conformance.py")
spec = importlib.util.spec_from_file_location("audit_conformance", path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

base = {
    "key": "contract_missing:tranche-4",
    "rule": "contract_missing",
    "scope": "tranche 4",
    "title": "Publish the tranche-4 delivery contract",
    "severity": "P0",
    "subject_count": 1,
    "dod": ["The tranche-4 delivery contract is published"],
    "owner": "T9",
    "acceptance": "python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --report",
    "depends_on": [],
}

def rows(**receipt):
    artefacts = module._delivery_artefacts(**base, **receipt)
    return artefacts["definition_of_done"]

open_rows = rows()
assert len(open_rows) == 1, open_rows
assert open_rows[0]["evidence"] == "open — no receipt", open_rows
assert open_rows[0]["met"] is False, open_rows

applied_rows = rows(
    receipt_applied={
        "contract_missing:tranche-4": {
            "card_id": "01a20ea0-1c60-73e0-a721-bd1393c163d6",
            "at": "2026-11-24T17:35:04+00:00",
        }
    },
    receipt_cleared=set(),
)
assert applied_rows[0]["evidence"].startswith(
    "applied to card 01a20ea0-1c60-73e0-a721-bd1393c163d6 at 2026-11-24T17:35:04+00:00"
), applied_rows
assert applied_rows[0]["met"] is False, "applied is not cleared"

cleared_rows = rows(receipt_applied={}, receipt_cleared={"contract_missing:tranche-4"})
assert cleared_rows[0]["met"] is True, cleared_rows
assert "cleared" in cleared_rows[0]["evidence"], cleared_rows

print("rework DoD evidence: open, applied and cleared are all honest (3/3)")
PY
