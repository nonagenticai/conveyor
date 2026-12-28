#!/usr/bin/env bash
# T12 acceptance closure — the 2026-12-20 close-or-reopen decision on T12's four recorded open
# acceptance items (issue #3132) and the 2026-12-23 re-measure of the two remaining items once
# their carriers (#3136, #3134) closed (issue #3479).
#
# @verify=T12P1.1 each recorded open acceptance item carries a measured outcome and evidence
# @verify=T12P1.2 the close-or-reopen and re-measure decisions are recorded consistently across the T12 record
# @verify=T12P2.1 the rollback exercise receipt is bound into the T12 record and its production residual stays exact
# @verify=T12P3.1 the conveyor-side spend-gate refusal and the budget-binding decision are recorded
# @verify=T12P4.1 the live benefit readings are bound to the T12 record and the benefit residual stays exact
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
    "the production rollback exercise through the deployment repository and GitOps remains GATED "
    "(docs/evidence/receipts/2094/P4-runtime-rollback.md, p42: applier); the delivered rollback "
    "receipt docs/evidence/t6/production-deploy-rollback.json exercises the disposable t6-drill "
    "workload through development_projects.rollback/ops.k8s_rollback and records the failed "
    "live-verify command and the rollback_exercise read-back, not the deployment-repository/GitOps "
    "route",
    "No T12/BCM acceptance verdict on the live benefit delta is recorded: B-LOOP is realized "
    "under the approved benefit_profile gate 01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c with baseline "
    "10.0 h and post 34.51 h against the 15 h target, but the live row still carries the "
    "withdrawn 10.0 h baseline (sourced to docs/plans/T12/evidence.md, which does not contain "
    "it) and the delta is not claimed",
]
NEW_REVIEW = "01a2936f-6c0c-75c1-938f-500d92eed3ac"
DELEGATION = "01a2757d-d272-74c5-ba5e-0c063c799f5b"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
T12_ID = "01a1d039-0d36-7de8-891c-4d3dcf110cf5"
AE = "docs/evidence/rework/T12/2026-12-20-closure"
AE2 = "docs/evidence/rework/T12/2026-12-23-acceptance"
T6_RECEIPT = "docs/evidence/t6/production-deploy-rollback.json"
P4_RECEIPT = "docs/evidence/receipts/2094/P4-runtime-rollback.md"
T10_BENEFITS = "docs/evidence/t10/live/benefits-list.json"
T10_APPROVALS = "docs/evidence/t10/live/approvals.json"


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


def open_items_of_review(markdown):
    match = re.search(r"(?ms)^## Open items\s*$(.*?)(?=^## |\Z)", markdown)
    if match is None:
        return None
    items = []
    for line in match.group(1).splitlines():
        line = line.strip()
        if not line or line.startswith("<!--"):
            continue
        line = re.sub(r"^(?:[-*+]|\d+[.)])\s+", "", line).strip()
        if line:
            items.append(norm(line))
    return items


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
        f"{AE}/evidence.md",
        f"{AE}/closure-review.md",
        f"{AE}/documents-get.json",
        f"{AE}/projects-get.json",
        f"{AE2}/evidence.md",
        f"{AE2}/closure-review.md",
        f"{AE2}/compose-input.json",
        f"{AE2}/gate-decide-input.json",
        f"{AE2}/gate-request-input.json",
        f"{AE2}/request-publish-input.json",
        f"{AE2}/publish-input.json",
        "docs/evidence/closure-open-items.json",
        "docs/evidence/claims.json",
        "docs/evidence/t6/production-deploy-rollback.json",
        "docs/evidence/receipts/2094/P4-runtime-rollback.md",
        "docs/evidence/t10/live/benefits-list.json",
        "docs/evidence/t10/live/approvals.json",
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
                   "/health", "200", "429 tool_budget_exceeded",
                   "01a249cc-06f0-7cad-902d-d23ace90d522", "01a249cc-1e1a-7a23-a066-ff10a2c2e6fe",
                   "ADR 0032", "B-LOOP", "34.51", "01a249be-43e0-7fd6-b9b7-e87836dadb71",
                   "withdrawn", "GATED", "p42: applier", "deployment repository and GitOps",
                   "production-deploy-rollback.json", "t6-drill", "rollback_exercise",
                   "realized", "01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c", "benefit_profile",
                   "Acceptance decision (2026-12-23)"):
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
    receipt = json.loads(text(T6_RECEIPT, base))
    assert receipt.get("schema") == "conveyor-t6-production-receipt/v1", receipt.get("schema")
    rb = receipt.get("rollback") or {}
    assert rb.get("deployed_digest") != rb.get("restored_digest"), "rollback digests are not distinct"
    assert rb.get("health_status") == 200 and rb.get("serving_digest") == rb.get("restored_digest")
    read_back = rb.get("read_back") or {}
    assert read_back.get("step") == "rollback_exercise", read_back.get("step")
    assert any(check.get("ok") for check in (read_back.get("ops_rollback") or {}).get("checks") or [])
    assert "t6-drill" in str(read_back.get("deployment") or "")
    p4 = norm(text(P4_RECEIPT, base))
    assert "p42: applier" in p4 and "Status: GATED" in p4 and "deployment repository and GitOps" in p4
    benefits = json.loads(text(T10_BENEFITS, base))
    loop = next((item for item in benefits.get("items", []) if item.get("reference") == "B-LOOP"), None)
    assert loop is not None and loop.get("status") == "realized", loop
    assert (loop.get("target") or {}).get("value") == 15.0, loop.get("target")
    approvals = json.loads(text(T10_APPROVALS, base))
    loop_gate = next((row for row in approvals if row.get("id") == "01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c"), None)
    assert loop_gate is not None and loop_gate.get("gate") == "benefit_profile", loop_gate
    assert loop_gate.get("status") == "approved", loop_gate.get("status")
    assert any(d.get("approver_id") == APPROVER and d.get("decision") == "approve"
               for d in loop_gate.get("decisions") or []), loop_gate.get("decisions")
    # Negative: dropping the production-path residual from the evidence record is refused.
    tmp = fixture_copy()
    try:
        path = tmp / "docs/plans/T12/evidence.md"
        path.write_text(path.read_text().replace("p42: applier", "resolved"))
        expect_refused(lambda: check_p1_1(tmp), "evidence loses the rollback residual")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p1_2(base=None):
    g = gate(base)
    ev = text("docs/plans/T12/evidence.md", base)
    review = text(f"{AE}/closure-review.md", base)
    new_review = text(f"{AE2}/closure-review.md", base)
    docs_get = json.loads(text(f"{AE}/documents-get.json", base))
    doc = docs_get.get("document", docs_get)
    readback = json.loads(text(f"{AE}/projects-get.json", base))
    project = readback.get("project", readback)
    meta = project.get("meta") or {}
    assert "reopened T12" in g, "manifest gate does not record the reopen decision"
    assert "Decision: reopen T12" in ev, "evidence.md does not record the reopen decision"
    assert "Acceptance decision (2026-12-23" in ev, "evidence.md does not record the 2026-12-23 re-measure"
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
    assert review_row is not None, "closure-open-items ledger has no row for the 2026-12-20 review"
    assert len(review_row.get("items", [])) == 2, review_row.get("items")
    assert all(item.get("carrier") for item in review_row.get("items", [])), review_row.get("items")
    # The 2026-12-23 live-act pack agrees with the evidence and the decision is under the delegation.
    compose = json.loads(text(f"{AE2}/compose-input.json", base))
    assert compose.get("category") == "closure-review" and compose.get("unit") == "T12"
    assert compose.get("project_id") == T12_ID, compose.get("project_id")
    assert compose.get("body") == new_review, "compose body differs from closure-review.md"
    assert "publishable" not in compose, "compose input must not set publishable (409 publish_requires_gate)"
    decide = json.loads(text(f"{AE2}/gate-decide-input.json", base))
    assert decide.get("decision") == "approve" and decide.get("delegation_ref") == DELEGATION
    request = json.loads(text(f"{AE2}/gate-request-input.json", base))
    assert request.get("gate") == "documents.publish" and request.get("kind") == "document.publish"
    assert request.get("project_id") == T12_ID and str(request.get("target", "")).startswith("document/")
    publish = json.loads(text(f"{AE2}/publish-input.json", base))
    assert publish.get("publish") is True
    assert DELEGATION in new_review and "2026-12-23" in new_review
    assert open_items_of_review(new_review) == [norm(item) for item in OPEN_ITEMS], (
        "the superseding closure review's Open items do not equal the measured residuals"
    )
    carriers = {item.get("carrier") for item in review_row.get("items", [])}
    # #3136 and #3134 are re-closed (2026-12-24, after the #3491 binding closed the reopened
    # gap); the two items are carried by the open catch-all #3069 while their text still cites
    # the original issues.
    assert carriers == {"issue:3069"}, carriers
    # Negative: a closed live row contradicts the reopen decision.
    tmp = fixture_copy()
    try:
        path = tmp / f"{AE}/projects-get.json"
        data = json.loads(path.read_text())
        data["project"]["status"] = "closed"
        path.write_text(json.dumps(data))
        expect_refused(lambda: check_p1_2(tmp), "live row closed against a reopen decision")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    # Negative: a superseding review claiming no open item while residuals are recorded is refused.
    tmp = fixture_copy()
    try:
        path = tmp / f"{AE2}/closure-review.md"
        text_now = path.read_text()
        start = text_now.index("## Open items")
        end = text_now.index("## Decision")
        path.write_text(text_now[:start] + "## Open items\n\nNone.\n\n" + text_now[end:])
        expect_refused(lambda: check_p1_2(tmp), "review claims None. while residuals are recorded")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p2_1(base=None):
    ev = text("docs/plans/T12/evidence.md", base)
    review = text(f"{AE2}/closure-review.md", base)
    g = gate(base)
    p4 = norm(text(P4_RECEIPT, base))
    for phrase in ("953ee444", "39527fcb", "2e576b8a", "42c1ee91", "revision", "/health", "200",
                   "production-deploy-rollback.json", "rollback_exercise", "t6-drill",
                   "deployment repository and GitOps", "p42: applier", "GATED"):
        assert phrase in ev, f"evidence.md lacks the rollback bind {phrase!r}"
    assert "deployment repository and GitOps" in review and "GATED" in review and "t6-drill" in review, (
        "closure review does not carry the rollback residual"
    )
    assert "Status: GATED" in p4 and "p42: applier" in p4, "P4 applier residual is no longer recorded GATED"
    assert norm(OPEN_ITEMS[0]) in g and any(norm(item) == norm(OPEN_ITEMS[0]) for item in acceptance_open(base)), (
        "manifest gate/acceptance_open does not keep the rollback residual"
    )
    assert all("#3136" not in item for item in acceptance_open(base)), "acceptance_open names the closed carrier #3136"
    assert "#3136" not in g, "manifest gate names the closed carrier #3136"
    # Negative: a closed carrier re-attached to the residual is refused.
    tmp = fixture_copy()
    try:
        path = tmp / "acceptance/programme/T12.toml"
        path.write_text(path.read_text().replace(
            "not the deployment-repository/GitOps route", "not the deployment-repository/GitOps route (carried by #3136)"
        ))
        expect_refused(lambda: check_p2_1(tmp), "rollback residual regains the closed carrier #3136")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    # Negative: dropping the P4 GATED residual is refused.
    tmp = fixture_copy()
    try:
        path = tmp / P4_RECEIPT
        path.write_text(path.read_text().replace("Status: GATED", "Status: DONE"))
        expect_refused(lambda: check_p2_1(tmp), "P4 applier residual loses GATED")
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
    review = text(f"{AE2}/closure-review.md", base)
    for phrase in ("B-LOOP", "01a24254-95b3-7965-a84b-7db46e35d455",
                   "01a24254-aa61-79ae-83fe-5e9671069ca9",
                   "01a249be-43e0-7fd6-b9b7-e87836dadb71", "34.51 h", "15 h", "draft",
                   "01a24266-9cad-7336-ab8f-e3d0cd70febc", "withdrawn",
                   "realized", "01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c", "benefit_profile",
                   "01a1e8a7-8b23-76a9-9114-aafb95f7a545"):
        assert phrase in ev, f"evidence.md lacks the benefit-clause record {phrase!r}"
    assert "benefit_profile" in review and "01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c" in review, (
        "closure review does not carry the benefit residual and its gate"
    )
    assert any(norm(item) == norm(OPEN_ITEMS[1]) for item in acceptance_open(base)), (
        "manifest acceptance_open does not keep the benefit residual"
    )
    assert all("#3134" not in item for item in acceptance_open(base)), "acceptance_open names the closed carrier #3134"
    assert "#3134" not in gate(base), "manifest gate names the closed carrier #3134"
    approvals = json.loads(text(T10_APPROVALS, base))
    loop_gate = next((row for row in approvals if row.get("id") == "01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c"), None)
    assert loop_gate is not None and loop_gate.get("gate") == "benefit_profile", loop_gate
    assert loop_gate.get("status") == "approved", loop_gate.get("status")
    decisions = loop_gate.get("decisions") or []
    assert any(d.get("approver_id") == APPROVER and d.get("decision") == "approve" for d in decisions), decisions
    assert not any(d.get("delegation_ref") or (d.get("via") or {}).get("delegation_ref") for d in decisions), (
        "the T10 benefit_profile approval is a human decision, not a delegate decision"
    )
    # Negative: the benefit item loses its accountable seat.
    tmp = fixture_copy()
    try:
        path = tmp / "docs/plans/T12/evidence.md"
        path.write_text(path.read_text().replace("01a24266-9cad-7336-ab8f-e3d0cd70febc", "no seat"))
        expect_refused(lambda: check_p4_1(tmp), "benefit item loses its accountable seat")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    # Negative: dropping the benefit residual from the manifest is refused.
    tmp = fixture_copy()
    try:
        path = tmp / "acceptance/programme/T12.toml"
        path.write_text(path.read_text().replace(
            "withdrawn 10.0 h baseline", "corrected baseline"
        ))
        expect_refused(lambda: check_p4_1(tmp), "benefit residual is rewritten in the manifest")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def check_p5_1(base=None):
    base = base or root
    g = gate(base)
    open_items = acceptance_open(base)
    assert open_items == OPEN_ITEMS, f"acceptance_open is {open_items!r}"
    ev = norm(text("docs/plans/T12/evidence.md", base))
    for item in OPEN_ITEMS:
        assert norm(item) in g, f"gate lacks residual item {item[:40]!r}"
        assert norm(item) in ev, "evidence.md does not repeat the residual item"
    assert "remains open on two recorded residual items" in g
    assert "it does not claim the acceptance met" in g
    for carrier in ("#3136", "#3134"):
        assert carrier not in g and all(carrier not in item for item in open_items)
    loop_gate = text("scripts/check-t12-loop-gate.py", base)
    assert "remains open on two recorded residual items" in loop_gate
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
    # After the 2026-12-26 record reset the T12 receipt re-run at the post-reset snapshot is
    # red on the open acceptance, the reset tranche (all tranches planned) and the missing
    # keyed scenario runs — not on acceptance-open alone.
    failure_ids = {str(item).split(" ", 1)[0] for item in receipt.get("failures", [])}
    assert failure_ids == {
        "acceptance-open", "T12-wsjf", "T12-product", "T12-artefact-standard",
        "T12-rework", "scope-coverage-missing", "gate",
    }, sorted(failure_ids)
    assert "acceptance-open" in receipt["failures"][0], receipt["failures"]
    by_id = {c.get("id"): c for c in receipt.get("checks", [])}
    for identifier, result in (("T12-project", "pass"), ("T12-loop-gate", "pass"), ("gate", "fail")):
        assert by_id.get(identifier, {}).get("result") == result, (
            f"receipt check {identifier} is {by_id.get(identifier, {}).get('result')!r}"
        )
    assert not any("closed-on-red" in f for f in receipt.get("failures", [])), receipt["failures"]
    row = claims_row(base)
    assert row.get("verdict") == "UNPROVEN", row.get("verdict")
    assert "acceptance-open" in str(row.get("reason") or ""), row.get("reason")
    provenance = json.loads(text("docs/evidence/rework/T12/output-provenance.json", base))
    ids = {r.get("id") for r in provenance.get("outputs", [])}
    assert len(provenance.get("outputs", [])) >= 35, len(provenance.get("outputs", []))
    assert NEW_REVIEW in ids, "output provenance does not include the 2026-12-20 closure review"
    ledger = json.loads(text("docs/evidence/closure-open-items.json", base))
    review_row = next((r for r in ledger["reviews"] if r.get("review") == f"output-{NEW_REVIEW}"), None)
    assert review_row is not None and len(review_row.get("items", [])) == 2
    # Negative: a green receipt against an open acceptance is refused.
    tmp = fixture_copy()
    try:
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

run T12P1.1 "each recorded open acceptance item carries a measured outcome and evidence"
run T12P1.2 "the close-or-reopen and re-measure decisions are recorded consistently across the T12 record"
run T12P2.1 "the rollback exercise receipt is bound into the T12 record and its production residual stays exact"
run T12P3.1 "the conveyor-side spend-gate refusal and the budget-binding decision are recorded"
run T12P4.1 "the live benefit readings are bound to the T12 record and the benefit residual stays exact"
run T12P5.1 "T12's status, manifest, gate, receipt and claim agree on the recorded decision"

exit "$fail"
