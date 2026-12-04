#!/usr/bin/env bash
# conveyor#1476 — the live delivery-contract Phase-G reviews, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=LR.1  every live delivery contract in the measured baseline carries a review on its
#                 own id (the receipts: 23 `architecture.reviews_record` rows, one per baseline
#                 contract, recorded by the conveyor-approver identity)
#   @verify=LR.2  the reviewed set is exactly the baseline set — no contract is missed and no
#                 contract is reviewed twice (the store refuses a second review per project and
#                 contract, and the seeder skips a reviewed id)
#
# The live measurement (the baseline SQL returns 0; the strict publish audit prints OK) is
# recorded on the issue after the publish.  This test reads the committed receipts and the
# seeder's own fixture.
#
# Usage: bash scripts/ci/tests/live_contract_reviews.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# The seeder's fixture: the prior selection, the refusal for a live contract with no prior, and
# the second-run no-op.
"$py" -I scripts/review-live-contracts.py --self-test >/dev/null

"$py" -I <<'PY'
import json
from pathlib import Path

DELEGATION = "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
LEVELS = {"compliant", "consistent", "conformant", "non_conformant"}

base = json.loads(Path("docs/evidence/live-contract-reviews/baseline.json").read_text())
missing = base["missing"]
assert len(missing) == 23, len(missing)
expected = {row["contract_id"] for row in missing}
assert len(expected) == 23, "the baseline repeats a contract"

journal = Path("docs/evidence/live-contract-reviews/journal.jsonl")
rows = [json.loads(line) for line in journal.read_text().splitlines() if line.strip()]
assert len(rows) == 23, len(rows)
assert {row["action"] for row in rows} == {"architecture.reviews_record"}
keys = [row["key"] for row in rows]
assert len(set(keys)) == 23, "a contract is reviewed twice"

# LR.1 — every baseline contract has a receipt whose row is on that contract id, by the approver.
# LR.2 — the receipt set is exactly the baseline set.
assert set(keys) == expected, sorted(expected - set(keys)) or "extra receipts"
levels = {}
for row in rows:
    evidence = Path(row["evidence"])
    assert evidence.exists(), evidence
    text = evidence.read_text(encoding="utf-8")
    payload = json.loads(text.split("## input", 1)[1].split("```json", 1)[1].split("```", 1)[0])
    result = json.loads(text.split("## result", 1)[1].split("```json", 1)[1].split("```", 1)[0])
    assert payload["contract_id"] == row["key"], row["key"]
    assert payload["delegation_ref"] == DELEGATION, row["key"]
    assert payload["level"] in LEVELS, (row["key"], payload["level"])
    levels[row["key"]] = payload["level"]
    re_record = (payload.get("evidence") or {}).get("re_record") or {}
    assert re_record.get("source_review_id"), row["key"]
    assert re_record.get("source_contract_id"), row["key"]
    assert result.get("id"), row["key"]
    assert result.get("contract_id") == row["key"], row["key"]
    assert result.get("reviewed_by") == APPROVER, (row["key"], result.get("reviewed_by"))

# The level is the prior verdict, never invented: the baseline names the source and its level.
by_contract = {row["contract_id"]: row for row in missing}
for contract_id, level in levels.items():
    assert level == by_contract[contract_id]["prior_level"], contract_id

print(f"live-contract reviews: {len(rows)} receipts, {len(levels)} contracts, levels "
      f"{sorted(set(levels.values()))}")
PY
