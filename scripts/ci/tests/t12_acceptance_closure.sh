#!/usr/bin/env bash
# T12 acceptance closure — the 2026-12-20 close-or-reopen decision on T12's four recorded open
# acceptance items (issue #3132).
#
# @verify=T12P1.1 each of the four recorded open acceptance items carries a measured outcome and evidence
# @verify=T12P1.2 the close-or-reopen decision is recorded consistently across the T12 record
# @verify=T12P2.1 the rollback exercise receipt is bound into the T12 record with its open carrier
# @verify=T12P3.1 the conveyor-side spend-gate refusal and the budget-binding decision are recorded
# @verify=T12P4.1 the live benefit baseline/delta is settled on the T12 record with its open carrier
# @verify=T12P5.1 T12's status, manifest, gate, receipt and claim agree on the recorded decision
#
# Offline: reads the committed record only (no network, no live transport, no design-pack build).
# Each scenario also proves its refusal on a mutated copy of the record.
#
# Usage: bash scripts/ci/tests/t12_acceptance_closure.sh [ID]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run() { # id description
  local id="$1" desc="$2" out
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    return 0
  fi
  IFS= read -r -d '' PY_SCRIPT <<'PY' || true
import copy
import json
import pathlib
import re
import shutil
import sys
import tempfile
import tomllib

root = pathlib.Path(sys.argv[1])
sid = sys.argv[2]

OPEN_ITEMS = [
    "the rollback exercise receipt does not record the command run and the production rollback "
    "through the deployment repository and GitOps remains GATED (carried by #3136)",
    "the live benefit clause has no recorded acceptance verdict: the B-LOOP baseline is withdrawn "
    "and the measured post of 34.51 h misses the 15 h target (carried by #3134)",
]
NEW_REVIEW = "01a2936f-6c0c-75c1-938f-500d92eed3ac"
DELEGATION = "01a2757d-d272-74c5-ba5e-0c063c799f5b"
T12_ID = "01a1d039-0d36-7de8-891c-4d3dcf110cf5"
AE = "docs/evidence/rework/T12/2026-12-20-closure"


def text(rel, base=None):
    path = (base or root) / rel
    assert path.is_file(), f"{rel} is missing"
    return path.read_text(encoding="utf-8")


def norm(value):
    return " ".join(str(value).split())


def manifest(base=None):
    return tomllib.loads(text("acceptance/programme/T12.toml", base))


def gate(base=None):
    return norm(manifest(base).get("project", {}).get("gate") or "")


def acceptance_open(base=None):
    value = manifest(base).get("project", {}).get("acceptance_open")
    assert isinstance(value, list), "acceptance_open is not a list"
    return [str(item) for item in value]


def claims_row(base=None):
    doc = json.loads(text("docs/evidence/claims.json", base))
    row = next((r for r in doc["rows"] if r.get("id") == "project:T12"), None)
    assert row is not None, "claims ledger has no project:T12 row"
    return row


def fixture_copy():
    """A minimal copy of the T12 record for negative fixtures."""
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="t12-closure-fixture-"))
    for rel in (
        "acceptance/programme/T12.toml",
        "docs/plans/T12/evidence.md",
        "docs/evidence/t12-live-953ee444.md",
        "docs/evidence/rework/T12.json",
        "docs/evidence/rework/T12/output-provenance.json",
        "docs/evidence/rework/T12/2026-12-20-closure/evidence.md",
        "docs/evidence/rework/T12/2026-12-20-closure/closure-review.md",
        "docs/evidence/rework/T12/2026-12-20-closure/documents-get.json",
        "docs/evidence/rework/T12/2026-12-20-closure/projects-get.json",
        "docs/evidence/closure-open-items.json",
        "docs/decisions/0032-budget-binding.md",
        "scripts/check-t12-loop-gate.py",
        "scripts/ci/gate_evidence.py",
        "scripts/ci/tests/test_audit_t12.py",
    ):
        dest = tmp / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(root / rel, dest)
    return tmp


def expect_refused(fn, label):
    try:
        fn()
    except AssertionError:
        return
    raise AssertionError(f"negative fixture was accepted: {label}")


def check_p1_1(base=None):
    ev = text("docs/plans/T12/evidence.md", base)
    g = gate(base)
    live = text("docs/evidence/t12-live-953ee444.md", base)
    for phrase in ("P7's live half", "Exercised on 2026-12-04 → 2026-12-06",
                   "docs/evidence/t12-live-953ee444.md", "rollback", "39527fcb", "42c1ee91",
                   "/health", "200", "GATED", "carried by #3136", "429 tool_budget_exceeded",
                   "01a249cc-06f0-7cad-902d-d23ace90d522", "01a249cc-1e1a-7a23-a066-ff10a2c2e6fe",
                   "ADR 0032", "B-LOOP", "34.51", "01a249be-43e0-7fd6-b9b7-e87836dadb71",
                   "withdrawn", "carried by #3134"):
        assert phrase in ev, f"evidence.md lacks the measured state {phrase!r}"
    for stale in (
        "remains open on four recorded items",
        "P7's live half was not exercised (owner ruling 2026-11-24)",
        "the rollback exercise was not run",
        "the budget refusal observed is the inference router's rather than a conveyor-side spend gate",
        "no live benefit delta is claimed",
    ):
        assert stale not in g, f"manifest gate still records the stale state {stale!r}"
    for marker in ("T12.P1.1", "T12.P2.1", "T12.P3.2", "429 tool_budget_exceeded",
                   "39527fcb", "42c1ee91"):
        assert marker in live, f"live receipt lacks {marker!r}"
    # Negative: drop one item's open carrier from the evidence record.
    tmp = fixture_copy()
    try:
        path = tmp / "docs/plans/T12/evidence.md"
        path.write_text(path.read_text().replace("carried by #3136", "carried by nobody"))
        expect_refused(lambda: check_p1_1(tmp), "evidence item loses its carrier")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p1_2(base=None):
    g = gate(base)
    ev = text("docs/plans/T12/evidence.md", base)
    review = text(f"{AE}/closure-review.md", base)
    docs_get = json.loads(text(f"{AE}/documents-get.json", base))
    doc = docs_get.get("document", docs_get)
    readback = json.loads(text(f"{AE}/projects-get.json", base))
    project = readback.get("project", readback)
    meta = project.get("meta") or {}
    assert "reopened T12" in g, "manifest gate does not record the reopen decision"
    assert "Decision: reopen T12" in ev, "evidence.md does not record the reopen decision"
    assert re.search(r"Reopen T12", review), "published closure review does not record the reopen decision"
    assert doc.get("id") == NEW_REVIEW and doc.get("published_at"), "closure review output is not published"
    assert "Reopen T12" in str(doc.get("body") or ""), "published closure review body does not record reopen"
    assert project.get("id") == T12_ID and project.get("status") == "active", (
        f"live project row status is {project.get('status')!r}, not 'active'"
    )
    assert meta.get("reopen_decision_ref") == DELEGATION, "live row does not cite the delegation decision"
    pins = [c for c in manifest(base).get("check", []) if c.get("id") == "T12-project"]
    assert len(pins) == 1 and pins[0].get("status") == "active", "manifest project pin is not active"
    row = claims_row(base)
    assert row.get("verdict") != "PROVEN", "project:T12 is still claimed PROVEN while acceptance is open"
    assert "acceptance-open" in str(row.get("reason") or ""), row.get("reason")
    ledger = json.loads(text("docs/evidence/closure-open-items.json", base))
    review_row = next((r for r in ledger["reviews"] if r.get("review") == f"output-{NEW_REVIEW}"), None)
    assert review_row is not None, "closure-open-items ledger has no row for the new review"
    carriers = {item.get("carrier") for item in review_row.get("items", [])}
    # #3136 and #3134 closed when PR #3266 merged, so the two items were re-homed to the open
    # catch-all #3069 (313796092a); their text still cites the original issues.
    assert carriers == {"issue:3069"}, carriers
    assert len(review_row.get("items", [])) == 2, review_row.get("items")
    # Negative: a closed live row contradicts the reopen decision.
    tmp = fixture_copy()
    try:
        (tmp / "docs/evidence/claims.json").write_text(text("docs/evidence/claims.json"))
        path = tmp / f"{AE}/projects-get.json"
        data = json.loads(path.read_text())
        data["project"]["status"] = "closed"
        path.write_text(json.dumps(data))
        expect_refused(lambda: check_p1_2(tmp), "live row closed against a reopen decision")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p2_1(base=None):
    ev = text("docs/plans/T12/evidence.md", base)
    review = text(f"{AE}/closure-review.md", base)
    g = gate(base)
    for phrase in ("953ee444", "39527fcb", "2e576b8a", "42c1ee91", "revision", "/health", "200",
                   "command run", "#3136"):
        assert phrase in ev, f"evidence.md lacks the rollback bind {phrase!r}"
    assert "command run" in review and "GATED" in review and "#3136" in review, (
        "closure review does not carry the rollback item's gap and carrier"
    )
    assert "#3136" in g and any("#3136" in item for item in acceptance_open(base)), (
        "manifest gate/acceptance_open does not keep the rollback item open with #3136"
    )
    # Negative: an item without its open carrier is refused.
    tmp = fixture_copy()
    try:
        path = tmp / "acceptance/programme/T12.toml"
        path.write_text(path.read_text().replace("(carried by #3136)", "(carried by nobody)"))
        expect_refused(lambda: check_p2_1(tmp), "rollback item loses its carrier")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p3_1(base=None):
    ev = text("docs/plans/T12/evidence.md", base)
    g = gate(base)
    for phrase in ("429 tool_budget_exceeded", "01a249cc-06f0-7cad-902d-d23ace90d522",
                   "01a249cc-1e1a-7a23-a066-ff10a2c2e6fe", "ADR 0032", "speech.synthesize"):
        assert phrase in ev, f"evidence.md lacks the spend-gate proof {phrase!r}"
    assert "inference router's rather than a conveyor-side spend gate" not in g, (
        "manifest gate still attributes the refusal to the inference router"
    )
    assert text("docs/decisions/0032-budget-binding.md", base).find("tenant-default") >= 0, (
        "ADR 0032 budget-binding decision is missing"
    )
    assert not any("budget" in item.lower() or "spend" in item.lower() for item in acceptance_open(base)), (
        "the discharged spend-gate item is still listed in acceptance_open"
    )


def check_p4_1(base=None):
    ev = text("docs/plans/T12/evidence.md", base)
    review = text(f"{AE}/closure-review.md", base)
    for phrase in ("B-LOOP", "01a24254-95b3-7965-a84b-7db46e35d455",
                   "01a24254-aa61-79ae-83fe-5e9671069ca9",
                   "01a249be-43e0-7fd6-b9b7-e87836dadb71", "34.51 h", "15 h", "draft",
                   "01a24266-9cad-7336-ab8f-e3d0cd70febc", "carried by #3134"):
        assert phrase in ev, f"evidence.md lacks the benefit-clause record {phrase!r}"
    assert "#3134" in review, "closure review does not carry the benefit item's carrier"
    assert any("#3134" in item for item in acceptance_open(base)), (
        "manifest acceptance_open does not keep the benefit item open with #3134"
    )
    # Negative: the benefit item loses its accountable seat.
    tmp = fixture_copy()
    try:
        path = tmp / "docs/plans/T12/evidence.md"
        path.write_text(path.read_text().replace("01a24266-9cad-7336-ab8f-e3d0cd70febc", "no seat"))
        expect_refused(lambda: check_p4_1(tmp), "benefit item loses its accountable seat")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p5_1(base=None):
    base = base or root
    g = gate(base)
    open_items = acceptance_open(base)
    assert open_items == OPEN_ITEMS, f"acceptance_open is {open_items!r}"
    for item in OPEN_ITEMS:
        assert norm(item) in g, f"gate lacks open item {item[:40]!r}"
        assert item.split(" (carried")[0][:40] in text("docs/plans/T12/evidence.md", base), (
            "evidence.md does not repeat the open item"
        )
    assert "remains open on two recorded items" in g
    assert "it does not claim the acceptance met" in g
    loop_gate = text("scripts/check-t12-loop-gate.py", base)
    assert "remains open on two recorded items" in loop_gate
    import importlib.util
    spec = importlib.util.spec_from_file_location(
        "t12_loop_gate_under_test", base / "scripts/check-t12-loop-gate.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.modules["t12_loop_gate_under_test"] = module
    spec.loader.exec_module(module)
    assert tuple(module.OPEN_ITEMS) == tuple(OPEN_ITEMS), module.OPEN_ITEMS
    audit_test = text("scripts/ci/tests/test_audit_t12.py", base)
    assert "2 open acceptance items recorded" in audit_test
    receipt = json.loads(text("docs/evidence/rework/T12.json", base))
    assert receipt.get("verdict") == "red", f"receipt verdict is {receipt.get('verdict')!r}"
    assert len(receipt.get("failures", [])) == 1, receipt.get("failures")
    assert "acceptance-open" in receipt["failures"][0], receipt["failures"]
    assert OPEN_ITEMS[0] in receipt["failures"][0]
    by_id = {c.get("id"): c for c in receipt.get("checks", [])}
    for identifier, result in (("T12-project", "pass"), ("T12-loop-gate", "pass"), ("gate", "pass")):
        assert by_id.get(identifier, {}).get("result") == result, (
            f"receipt check {identifier} is {by_id.get(identifier, {}).get('result')!r}"
        )
    assert not any("closed-on-red" in f for f in receipt.get("failures", [])), receipt["failures"]
    row = claims_row(base)
    assert row.get("verdict") == "UNPROVEN", row.get("verdict")
    assert "acceptance-open" in str(row.get("reason") or ""), row.get("reason")
    provenance = json.loads(text("docs/evidence/rework/T12/output-provenance.json", base))
    ids = {r.get("id") for r in provenance.get("outputs", [])}
    assert len(provenance.get("outputs", [])) == 35, len(provenance.get("outputs", []))
    assert NEW_REVIEW in ids, "output provenance does not include the new closure review"
    ledger = json.loads(text("docs/evidence/closure-open-items.json", base))
    review_row = next((r for r in ledger["reviews"] if r.get("review") == f"output-{NEW_REVIEW}"), None)
    assert review_row is not None and len(review_row.get("items", [])) == 2
    # Negative: a green receipt against an open acceptance is refused.
    tmp = fixture_copy()
    try:
        (tmp / "docs/evidence/claims.json").write_text(text("docs/evidence/claims.json"))
        (tmp / "scripts/ci/tests").mkdir(parents=True, exist_ok=True)
        shutil.copy2(root / "scripts/ci/tests/test_audit_t12.py", tmp / "scripts/ci/tests/test_audit_t12.py")
        path = tmp / "docs/evidence/rework/T12.json"
        data = json.loads(path.read_text())
        data["verdict"] = "green"
        data["failures"] = []
        path.write_text(json.dumps(data))
        expect_refused(lambda: check_p5_1(tmp), "green receipt against an open acceptance")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


checks = {
    "T12P1.1": check_p1_1,
    "T12P1.2": check_p1_2,
    "T12P2.1": check_p2_1,
    "T12P3.1": check_p3_1,
    "T12P4.1": check_p4_1,
    "T12P5.1": check_p5_1,
}
try:
    checks[sid]()
except AssertionError as error:
    print(error)
    sys.exit(1)
except (OSError, KeyError, ValueError, json.JSONDecodeError) as error:
    print(f"{type(error).__name__}: {error}")
    sys.exit(1)
PY
  if out="$(printf '%s' "$PY_SCRIPT" | python3 -I - "$ROOT" "$id" 2>&1)"; then
    ok "$id $desc"
  else
    bad "$id $desc — $(printf '%s' "$out" | tail -1)"
  fi
}

run T12P1.1 "each of the four recorded open acceptance items carries a measured outcome and evidence"
run T12P1.2 "the close-or-reopen decision is recorded consistently across the T12 record"
run T12P2.1 "the rollback exercise receipt is bound into the T12 record with its open carrier"
run T12P3.1 "the conveyor-side spend-gate refusal and the budget-binding decision are recorded"
run T12P4.1 "the live benefit baseline/delta is settled on the T12 record with its open carrier"
run T12P5.1 "T12's status, manifest, gate, receipt and claim agree on the recorded decision"

exit "$fail"
