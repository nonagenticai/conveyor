#!/usr/bin/env bash
# standards_decisions.sh — a recorded gate approval is a decision artefact (conveyor#1925).
#
# The decision category used to instance every card a document or a rework key named; 102 of
# those cards carried no approval at all, so their decision sections were absent by construction
# and grew the evidence ratchet. A card is a decision subject only when its gate was exercised,
# and the decision rows are the approval and its approval_decision record.
#
# The ids bind here:
#   @verify=DEC.1.1  a non-archived card with a card-scoped approval and a recorded decision is a
#       decision subject.
#   @verify=DEC.1.2  a card with no approval is not a decision subject, even when a document or a
#       rework key names it.
#   @verify=DEC.1.3  an archived card is not a decision subject, even with an approval.
#   @verify=DEC.2.1  an approved approval plus its decision row evidences the decision sections,
#       naming the gate, kind, decision and approver.
#   @verify=DEC.2.2  a pending approval with no decision row is not reported as a decision: the
#       row states no decision and no approver.
#
# Run: bash scripts/ci/tests/standards_decisions.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

# The generator's own self-test carries the subject and section cases (self_test_card_decisions);
# this file proves the same rule again over its own synthetic work data below.
echo "== DEC.1.1-DEC.2.2 python3 -I scripts/generate-standards.py --self-test"
python3 -I scripts/generate-standards.py --self-test

python3 -I - <<'PY'
import importlib.util
import json
from pathlib import Path

path = Path("scripts/generate-standards.py")
spec = importlib.util.spec_from_file_location("generate_standards", path)
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)

card = {"id": "c1", "key": "C1", "title": "Card one", "board_id": "b1", "archived_at": None}
archived = {**card, "id": "c2", "key": "C2", "archived_at": "2026-12-02T00:00:00Z"}
documented = {**card, "id": "c3", "key": "C3"}
reworked = {**card, "id": "c4", "key": "C4", "meta": {"rework_key": "RK1"}}
pending_card = {**card, "id": "c5", "key": "C5"}
approval = {
    "id": "ap1", "card_id": "c1", "project_id": "p1", "gate": "deploy", "kind": "release",
    "status": "approved", "created_at": "2026-12-01T00:00:00Z",
}
archived_approval = {
    "id": "ap2", "card_id": "c2", "project_id": "p1", "gate": "deploy", "kind": "release",
    "status": "approved", "created_at": "2026-12-02T00:00:00Z",
}
pending_approval = {
    "id": "ap3", "card_id": "c5", "project_id": "p1", "gate": "deploy", "kind": "release",
    "status": "pending", "created_at": "2026-12-03T00:00:00Z",
}
decision = {
    "id": "dec1", "approval_id": "ap1", "decision": "approved", "approver_name": "Ada",
    "decided_by_kind": "human", "created_at": "2026-12-01T01:00:00Z",
}
snapshot = {
    "programme": {
        "programme": [{"id": "pg1", "name": "Programme"}],
        "projects": [{"id": "p1", "key": "P1", "programme_id": "pg1"}],
    },
    "work": {
        "boards": [{"id": "b1", "project_id": "p1"}],
        "cards": [card, archived, documented, reworked, pending_card],
        "approvals": [approval, archived_approval, pending_approval],
        "approval_decisions": [decision],
    },
    # The card_id document and the rework key name c3/c4 but decide nothing.
    "artefacts": {"documents": [{
        "id": "d3", "category": "evidence", "card_id": "c3", "project_id": "p1",
    }]},
}

card_subjects = {row["id"]: row for row in gen.build_subjects(snapshot)["card"]}
template = json.loads(Path("seed/output-standard.json").read_text(encoding="utf-8"))["templates"]["decision"]
# DEC.1.1: the approval-carrying live card is a decision subject.
assert "c1" in card_subjects and gen.applies(
    template, "decision", card_subjects["c1"], snapshot, {}
), "an approval-carrying live card is a decision subject"
# DEC.1.2: no approval, no decision — a card_id document or a rework key instances the card for
# its document category but is not a recorded decision.
for card_id, why in (("c3", "a card_id document"), ("c4", "a rework key")):
    assert card_id in card_subjects, f"{why} instances the card for its document category"
    assert not gen.applies(template, "decision", card_subjects[card_id], snapshot, {}), (
        f"{why} alone is not a decision subject")
# DEC.1.3: an archived card is history, even when an approval names it.
assert "c2" not in card_subjects, "an archived card is not a decision subject"
# A pending approval is an open decision, so the card is a subject; the decision is not stated.
assert "c5" in card_subjects, "a pending approval still makes the card a decision subject"
approved_subject = {"kind": "card", "id": "c1", "key": "C1", "title": "Card one", "project_id": "p1"}
rows = gen.computed_rows("card_decisions", {}, snapshot, approved_subject, {})
assert len(rows) == 1, rows
# DEC.2.1: the approved decision names the gate, kind, decision and approver in every required
# decision section.
assert rows[0]["gate"] == "deploy" and rows[0]["kind"] == "release", rows
assert rows[0]["decision"] == "approved" and rows[0]["approver_name"] == "Ada", rows
assert "deploy" in rows[0]["title"] and "approved" in rows[0]["title"], rows
assert "Ada" in rows[0]["title"], rows
for heading in template["required"]:
    section = gen.resolve_section(
        heading, template, "decision", approved_subject, snapshot,
        Path("docs/design/docs"), {}, item_limit=None,
    )
    assert section["status"] == "evidenced", (heading, section["status"])
    composed = section["sources"][0]["rows"]
    assert composed[0]["gate"] == "deploy" and composed[0]["kind"] == "release", composed
    assert composed[0]["decision"] == "approved", composed
    assert composed[0]["approver_name"] == "Ada", composed

# DEC.2.2: the pending approval carries no decision row; the page states the open approval and
# never reports a decision or an approver.
pending_subject = {"kind": "card", "id": "c5", "key": "C5", "title": "Card five", "project_id": "p1"}
pending_rows = gen.computed_rows("card_decisions", {}, snapshot, pending_subject, {})
assert len(pending_rows) == 1, pending_rows
assert pending_rows[0]["decision"] is None and pending_rows[0]["approver_name"] is None, pending_rows
assert "no decision recorded" in pending_rows[0]["title"], pending_rows[0]["title"]
assert "approved" not in pending_rows[0]["title"], pending_rows[0]["title"]
pending_section = gen.resolve_section(
    "Decision", template, "decision", pending_subject, snapshot,
    Path("docs/design/docs"), {}, item_limit=None,
)
assert pending_section["sources"][0]["rows"][0]["decision"] is None, pending_section
assert "approved" not in json.dumps(pending_section["sources"][0]["rows"]), pending_section

print("standards_decisions: DEC.1.1-DEC.1.3 subjects; DEC.2.1-DEC.2.2 decision rows")
PY

echo "standards_decisions: OK — an approval supplies the decision, a document or rework key does not"
