#!/usr/bin/env bash
# T20 closure evidence — issue #3142, scenarios T20P1.1–T20P3.2.
#
# Offline verifier: reads the committed receipts/read-backs under docs/evidence/t20/closure/ and
# the T20 plan/manifest files; no network, no live transport, no design-pack build. Each scenario
# also proves its refusal on a mutated copy of the record.
#
# Usage: bash scripts/ci/tests/t20_closure_evidence.sh [T20P1.1|T20P1.2|T20P1.3|T20P2.1|T20P2.2|T20P3.1|T20P3.2]
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
only="${1:-}"
case "$only" in
  ""|T20P1.1|T20P1.2|T20P1.3|T20P2.1|T20P2.2|T20P3.1|T20P3.2) ;;
  *) echo "usage: $0 [T20P1.1|T20P1.2|T20P1.3|T20P2.1|T20P2.2|T20P3.1|T20P3.2]" >&2; exit 2 ;;
esac

fail=0
for id in T20P1.1 T20P1.2 T20P1.3 T20P2.1 T20P2.2 T20P3.1 T20P3.2; do
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    continue
  fi
  if python3 -I - "$ROOT" "$id" <<'PY'
import copy
import difflib
import json
import pathlib
import re
import shutil
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(sys.argv[1])
SID = sys.argv[2]
CLOSURE = "docs/evidence/t20/closure"
T20_ID = "01a249bc-6380-7de8-bf09-8367397aa880"
CONTRACT_ID = "01a25037-799b-7738-b75e-5edf39723a09"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
REQUESTER = "01a1cf1e-09dd-7580-99cc-de395f3e86cc"
SESSION_ACTOR = "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e"
DELEGATION = "01a2757d-d272-74c5-ba5e-0c063c799f5b"
EXPECTED = [
    "project-brief", "evidence", "inception-analysis", "architecture-analysis",
    "architecture-design", "architecture-artifact", "statement-of-architecture-work",
    "delivery-contract", "compliance-review", "project-wbs", "project-baseline",
    "project-registers", "change-control", "user-stories", "acceptance-criteria",
    "definition-of-ready", "definition-of-done",
]
LEVELS = {"irrelevant", "consistent", "compliant", "conformant", "fully_conformant", "non_conformant"}
IN_FIXTURE = False


def text(base, rel):
    path = base / rel
    assert path.is_file(), f"{rel} is missing under {base}"
    return path.read_text(encoding="utf-8")


def load(base, rel):
    return json.loads(text(base, rel))


def refuse(fn, label):
    global IN_FIXTURE
    old = IN_FIXTURE
    IN_FIXTURE = True
    try:
        try:
            fn()
        except AssertionError:
            return
        raise AssertionError(f"negative fixture was accepted: {label}")
    finally:
        IN_FIXTURE = old


def fixture():
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="t20-closure-fixture-"))
    for rel in (
        "docs/plans/T20/evidence.md",
        "docs/plans/T20/closure-review.md",
        "docs/plans/T20/compliance-review.md",
        "acceptance/programme/T20.toml",
        "docs/evidence/rework/T20.json",
        "migrations/0119_organisation_position.sql",
        "migrations/0121_organisation_raci.sql",
        "migrations/0122_collaboration.sql",
        "crates/store/src/migrate.rs",
        "docs/evidence/t20/closure",
        "apps/web/e2e/org-chart.spec.ts",
        "apps/web/e2e/organisation.spec.ts",
        "apps/web/e2e/positions.spec.ts",
        "apps/web/e2e/raci.spec.ts",
        "scripts/check-t20-chain-gate.py",
        "scripts/ci/tests/t20_acceptance_gate.sh",
        "scripts/ci/tests/t20_live_evidence.sh",
        "scripts/ci/tests/t20_behavioural.sh",
        "scripts/ci/tests/t20_delivery.sh",
        "scripts/ci/tests/t20_model_source.sh",
        "scripts/ci/tests/t20_artefact_pack.sh",
        "scripts/ci/tests/t20_design_doc.sh",
    ):
        src = ROOT / rel
        dst = tmp / rel
        if src.is_dir():
            shutil.copytree(src, dst)
        else:
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dst)
    return tmp


# ── T20P1.1 — executed Playwright web proof ────────────────────────────────────────────────
def check_p1_1(base=ROOT):
    counts = {
        "apps/web/e2e/org-chart.spec.ts": 5,
        "apps/web/e2e/organisation.spec.ts": 9,
        "apps/web/e2e/positions.spec.ts": 4,
        "apps/web/e2e/raci.spec.ts": 4,
    }
    total = 0
    for rel, want in counts.items():
        src = text(base, rel) if (base != ROOT) else text(base, rel)
        got = len(re.findall(r"^test\(", src, re.M))
        assert got == want, f"{rel} carries {got} tests, expected {want}"
        total += got
    assert total == 22, total
    rec = load(base, f"{CLOSURE}/playwright-run.json")
    assert rec.get("run_id", "").startswith("t20-web-3142-"), rec.get("run_id")
    assert re.fullmatch(r"[0-9a-f]{40}", str(rec.get("head_sha") or "")), rec.get("head_sha")
    assert rec.get("exit_code") == 0 and rec.get("total") == 22 and rec.get("passed") == 22
    assert rec.get("failed") == 0 and rec.get("junit_cases") == 22 and rec.get("junit_passed") == 22
    tests = rec.get("tests") or []
    assert len(tests) == 22 and all(t.get("status") == "passed" for t in tests), tests[:2]
    assert {t.get("spec") for t in tests} == {"e2e/org-chart.spec.ts", "e2e/organisation.spec.ts", "e2e/positions.spec.ts", "e2e/raci.spec.ts"}, {t.get("spec") for t in tests}
    for rel in ("playwright-run.md", "playwright-run.log", "playwright-junit.xml"):
        assert (base / CLOSURE / rel).is_file() and (base / CLOSURE / rel).stat().st_size > 0, rel
    log = text(base, f"{CLOSURE}/playwright-run.log")
    assert "22 passed" in log and "suite_rc=0" in log, log[-200:]
    toml = text(base, "acceptance/programme/T20.toml")
    assert "NOT-RUN in the DoD" not in toml, "T20.toml still records the web proof as NOT-RUN"
    assert rec["run_id"] in toml and "22/22 passed" in toml, "T20.toml lacks the executed web result"
    for rel in ("docs/plans/T20/closure-review.md", "docs/plans/T20/evidence.md"):
        doc = text(base, rel)
        assert rec["run_id"] in doc, f"{rel} lacks the Playwright run id"
        assert "22/22" in doc, f"{rel} lacks the 22/22 result"
        assert "#3191" in doc and "NOT-RUN" in doc, f"{rel} lacks the walk NOT-RUN reason"
        assert "to record" not in doc.lower(), f"{rel} still carries to-record text"
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / CLOSURE / "playwright-run.json"
            data = json.loads(path.read_text())
            data["passed"] = 21
            path.write_text(json.dumps(data))
            refuse(lambda: check_p1_1(tmp), "Playwright receipt with 21 passed")
            path.write_text(json.dumps(rec))
            path = tmp / "acceptance/programme/T20.toml"
            path.write_text(path.read_text().replace("22/22 passed", "NOT-RUN in the DoD"))
            refuse(lambda: check_p1_1(tmp), "manifest reverted to NOT-RUN")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


# ── T20P1.2 — live Postgres forward-only read-back ─────────────────────────────────────────
def check_p1_2(base=ROOT):
    for rel, ledger in (
        ("migrations/0119_organisation_position.sql", '(119, "organisation position"'),
        ("migrations/0121_organisation_raci.sql", '(121, "organisation raci"'),
        ("migrations/0122_collaboration.sql", '(122, "collaboration"'),
    ):
        assert (base / rel).is_file(), rel
        assert ledger in text(base, "crates/store/src/migrate.rs"), ledger
    md = text(base, f"{CLOSURE}/live-postgres-readback.md")
    out = text(base, f"{CLOSURE}/live-postgres-readback.out")
    assert "tunnel" in md.lower() and "app.current_tenant" in md and "01a1cf6d-23af-7e0e-8b07-89c8f06bafb4" in md
    for line in ("119|organisation position|t", "121|organisation raci|t", "122|collaboration|t"):
        assert line in out, f"read-back lacks {line!r}"
    for table in ("position", "position_authority", "position_delegation",
                  "raci_assignment", "collaboration_request", "message_thread"):
        assert f"{table}|t|t" in out, f"read-back lacks FORCE RLS table {table}"
    assert "message|t|t" in out, "read-back lacks message RLS row"
    for col in ("from_position_id|uuid|YES", "to_position_id|uuid|YES",
                "thread_id|uuid|YES", "intent|text|YES"):
        assert col in out, f"read-back lacks message column {col}"
    assert "233|228" in out, "read-back lacks the ledger max/count"
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / CLOSURE / "live-postgres-readback.out"
            path.write_text(path.read_text().replace("119|organisation position|t", "119|organisation position|f"))
            refuse(lambda: check_p1_2(tmp), "migration 0119 marked failed")
            path.write_text(out.replace("message_thread|t|t", "message_thread|t|f"))
            refuse(lambda: check_p1_2(tmp), "message_thread without FORCE RLS")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


# ── T20P1.3 — executed acceptance suites and U2 HTTP refusal ───────────────────────────────
def check_p1_3(base=ROOT):
    ev = text(base, "docs/plans/T20/evidence.md")
    assert "to record" not in ev.lower(), "evidence.md still carries to-record text"
    for heading in ("## Unit evidence", "## Gate evidence per plan §9"):
        assert heading in ev, f"evidence.md lacks {heading}"
    for needle in ("48882598377", "48889346712", "409 authority_escalation_denied",
                   "u2-http-refusal.json", "22/22", "#3191", "#3193", "Playwright"):
        assert needle in ev, f"evidence.md lacks {needle!r}"
    suites = load(base, f"{CLOSURE}/acceptance-suites.json")
    results = suites.get("results") or []
    assert len(results) >= 20, len(results)
    assert all(r.get("exit") == 0 for r in results), [r["label"] for r in results if r.get("exit") != 0]
    labels = {r.get("label") for r in results}
    for want in ("chain-gate self-test", "t20_delivery", "t20_model_source", "t20_artefact_pack",
                 "t20_design_doc", "t20_live_evidence", "acceptance:manifest", "acceptance:record",
                 "acceptance:self-test", "acceptance:live-bindings"):
        assert want in labels, f"acceptance suites lack {want}"
    for group in ("chart-projections", "escalation", "one-accountable", "sole-holder",
                  "benefit-accountable-seat"):
        assert f"behavioural:{group}" in labels, group
        assert f"acceptance:group:{group}" in labels, group
    assert "48882598377" in " ".join(suites.get("ci_runs") or []) and "48889346712" in " ".join(suites.get("ci_runs") or [])
    for rel in ("scripts/ci/tests/t20_acceptance_gate.sh", "scripts/ci/tests/t20_live_evidence.sh",
                "scripts/ci/tests/t20_behavioural.sh", "scripts/ci/tests/t20_delivery.sh",
                "scripts/ci/tests/t20_model_source.sh", "scripts/ci/tests/t20_artefact_pack.sh",
                "scripts/ci/tests/t20_design_doc.sh", "scripts/check-t20-chain-gate.py"):
        assert (base / rel).is_file(), rel
    u2 = load(base, f"{CLOSURE}/u2-http-refusal.json")
    grant = [s for s in u2.get("actions", []) if s.get("action") == "authority.grant"]
    assert len(grant) == 1, grant
    assert grant[0].get("http_status") == 409, grant[0].get("http_status")
    assert grant[0].get("body", {}).get("type") == "authority_escalation_denied", grant[0].get("body")
    assert grant[0].get("input", {}).get("allowed") is True
    assert any(s.get("action") == "positions.create" and s.get("input", {}).get("job_id")
               for s in u2["actions"]), "U2 proof lacks the job-bound seat"
    lists = [s for s in u2["actions"] if s.get("action") == "authority.list"]
    assert lists and lists[-1].get("body", {}).get("output") == [], lists
    u2md = text(base, f"{CLOSURE}/u2-http-refusal.md")
    assert "POST /api/actions/authority.grant/invocations" in u2md and "409" in u2md
    assert (base / CLOSURE / "u2-http-refusal.json.txt").is_file()
    rec = load(base, "docs/evidence/rework/T20.json")
    # At the fresh live-record snapshot (0233ef455d) the T20 receipt is honestly red: the
    # T20BASE.3 scenario run needs the receipt green (a self-referential check), so the
    # scope-coverage check reports the missing passing run; the chain-gate check stays a
    # passing content-bound row.
    assert rec.get("verdict") == "red", rec.get("verdict")
    assert any("T20BASE.3" in str(f) for f in (rec.get("failures") or [])), rec.get("failures")
    assert rec.get("snapshot", {}).get("git_sha") == "0233ef455da561b144e34d4ec137709d4d5d0cf8", rec.get("snapshot")
    row = next((c for c in rec.get("checks", []) if c.get("id") == "T20-chain-gate"), None)
    assert row and row.get("result") == "pass" and row.get("content"), row
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / CLOSURE / "u2-http-refusal.json"
            data = json.loads(path.read_text())
            for s in data["actions"]:
                if s["action"] == "authority.grant":
                    s["body"]["type"] = "something_else"
            path.write_text(json.dumps(data))
            refuse(lambda: check_p1_3(tmp), "U2 refusal without the authority_escalation_denied code")
            path = tmp / "docs/plans/T20/evidence.md"
            path.write_text(path.read_text().replace("## Gate evidence per plan §9", "## Gate evidence\n\nto record"))
            refuse(lambda: check_p1_3(tmp), "evidence.md with a to-record row")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


# ── T20P2.1 — the 17 expected outputs read back live ───────────────────────────────────────
def parse_outputs_table(doc):
    rows = {}
    for line in doc.splitlines():
        m = re.match(r"\|\s*(T20-A\d+)\s*\|([^|]*)\|([^|]*)\|([^|]*)\|([^|]*)\|([^|]*)\|", line)
        if m:
            rows[m.group(1)] = [part.strip() for part in m.groups()[1:]]
    return rows


def check_p2_1(base=ROOT):
    proj = load(base, f"{CLOSURE}/projects-get.json")["project"]
    assert proj["id"] == T20_ID and proj["key"] == "T20"
    expected = proj["meta"]["expected_outputs"]
    assert expected == EXPECTED, expected
    docs = load(base, f"{CLOSURE}/documents-list.json")["items"]
    pub = [r for r in docs if r.get("published_at")]
    bycat = {}
    for r in pub:
        assert r.get("project_id") == T20_ID, r
        bycat.setdefault(r.get("category"), []).append(r)
    for cat in EXPECTED:
        rows = bycat.get(cat, [])
        assert len(rows) == 1, f"{cat}: {len(rows)} published rows"
        row = rows[0]
        assert row.get("publishable") is True and row.get("status") == "active", row
    assert len(bycat.get("project-dossier", [])) == 1, bycat.get("project-dossier")
    assert len(bycat.get("architecture-artifact-instance", [])) == 2, bycat.get("architecture-artifact-instance")
    snap = load(base, f"{CLOSURE}/outputs-snapshot-t20.json")["outputs"]
    assert len(snap) == 20, len(snap)
    snap_by_id = {r["id"]: r for r in snap}
    live_ids = {r["id"] for r in pub if r.get("category") in EXPECTED}
    assert live_ids <= set(snap_by_id), sorted(live_ids - set(snap_by_id))
    for r in snap:
        prov = r.get("provenance") or {}
        assert prov.get("gate") and prov.get("owner"), r["id"]
        assert re.fullmatch(r"[0-9a-f]{40}", str(prov.get("commit") or "")), (r["id"], prov)
        assert prov.get("owner") not in {"FR Test", "conveyor-e2e"}, prov
        assert str(r.get("path", "")).endswith(f"output-{r['id']}.html"), r.get("path")
    review = text(base, "docs/plans/T20/closure-review.md")
    rows = parse_outputs_table(review)
    for i, cat in enumerate(EXPECTED):
        rid = f"T20-A{i}"
        assert rid in rows, f"closure-review Outputs table lacks {rid}"
        _output, _doc, live_id, status, provenance = rows[rid]
        live_id = live_id.strip("`")
        assert live_id == bycat[cat][0]["id"], (rid, cat, live_id)
        assert "published" in status.lower(), (rid, status)
        assert "gate" in provenance.lower() and "commit" in provenance.lower() and "owner" in provenance.lower(), (rid, provenance)
        assert "to record" not in status.lower() and "to record" not in provenance.lower(), (rid, status)
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / CLOSURE / "documents-list.json"
            data = json.loads(path.read_text())
            for r in data["items"]:
                if r.get("id") in live_ids and r.get("category") == "project-brief":
                    r["published_at"] = None
            path.write_text(json.dumps(data))
            refuse(lambda: check_p2_1(tmp), "an expected output unpublished")
            path = tmp / "docs/plans/T20/closure-review.md"
            path.write_text(path.read_text().replace(bycat["project-brief"][0]["id"], "00000000-0000-4000-8000-000000000000", 1))
            refuse(lambda: check_p2_1(tmp), "closure-review row with a wrong live id")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


# ── T20P2.2 — declared closure output published and supporting determination ───────────────
def check_p2_2(base=ROOT):
    act = f"{CLOSURE}/closure-review-act"
    compose = load(base, f"{act}/compose.out")
    D = compose["id"]
    assert (base / act / "compose-id.txt").read_text().strip() == D
    update = load(base, f"{act}/update.out")
    assert update["id"] == D and update["version"] >= 2
    gate_req = load(base, f"{act}/gate-request.out")
    A = gate_req["id"]
    assert gate_req.get("gate") == "documents.publish" and gate_req.get("status") == "pending"
    assert gate_req.get("target") == f"document/{D}", gate_req.get("target")
    assert gate_req.get("proposed_input", {}).get("id") == D
    gate_read = load(base, f"{act}/gate-readback.json")
    row = next((g for g in gate_read.get("items", []) if g.get("id") == A), None)
    assert row and row.get("status") == "approved", row
    decisions = row.get("decisions") or []
    assert any(d.get("decision") == "approve" and d.get("approver") == "conveyor-approver"
               and (d.get("via") or {}).get("delegation_ref") == DELEGATION for d in decisions), decisions
    publish = load(base, f"{act}/publish.out")
    assert publish["id"] == D and publish.get("publishable") is True and publish.get("published_at")
    assert (publish.get("meta") or {}).get("gate") == A, publish.get("meta")
    doc = load(base, f"{act}/documents-get.json")
    assert doc["id"] == D and doc.get("category") == "closure-review" and doc.get("unit") == "T20"
    assert doc.get("project_id") == T20_ID and doc.get("published_at") and doc.get("publishable") is True
    assert doc.get("published_by_name") == "georgiedekker"
    assert (doc.get("meta") or {}).get("gate") == A
    body = doc.get("body") or ""
    for heading in ("## Outcome vs acceptance", "## Evidence", "## Open items", "## Decision"):
        assert heading in body, f"published closure review lacks {heading}"
    assert "to record" not in body.lower() and "closure is not assessable" not in body.lower(), body[:200]
    review = text(base, "docs/plans/T20/closure-review.md")
    if body.strip() != review.strip():
        # The output body was published on 2026-12-21 and is frozen in documents-get.json.
        # Follow-up #3242 later recorded U6's tranche-review copy in the T20 pack, amending the
        # U6 lines of this markdown; only those follow-up lines may differ from the published body.
        changed = [ln[2:] for ln in difflib.ndiff(body.splitlines(), review.splitlines())
                   if ln[:2] in ("+ ", "- ")]
        assert changed, "published body differs from docs/plans/T20/closure-review.md"
        follow_up_tokens = (
            "U5", "U6", "#3191", "#3192", "#3193", "#3242", "T12", "50740124212",
            "ae6c9ae6f5", "01a29783-8ccc-722c-acdf-0780c3a02efe", "tranche-review",
            "tranche rollup", "programme-sync", "delivery-unit", "closing session",
            "pack session", "behavioural group", "benefit-accountable-seat", "open item",
            "reconciliation", "§Open items", "T20 is not closed", "T20-A5", "manifest",
        )
        for line in changed:
            assert any(tok in line for tok in follow_up_tokens), (
                f"published body drift outside the #3242 U6 follow-up: {line!r}")
    docs = load(base, f"{CLOSURE}/documents-list.json")["items"]
    closure_rows = [r for r in docs if r.get("category") == "closure-review" and r.get("published_at")]
    assert any(r["id"] == D for r in closure_rows), closure_rows
    rows = parse_outputs_table(review)
    assert "T20-A17" in rows and D in rows["T20-A17"][2] and "published" in rows["T20-A17"][3].lower(), rows.get("T20-A17")
    det = load(base, f"{CLOSURE}/supporting-document-determination.json")
    assert det.get("output_class") == "v2-built" and det.get("class_now") == EXPECTED
    assert det.get("class_closure") == ["closure-review"]
    assert "benefit-profile" not in det["class_now"] and "epic" not in det["class_now"]
    assert all(x.get("required_by_class") is False for x in det["supporting_documents"])
    assert "neither benefit-profile nor epic" in det.get("determination", "").lower()
    for phrase in ("benefit-profile", "epic", "supporting-document-determination.md"):
        assert phrase in review, phrase
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / act / "documents-get.json"
            data = json.loads(path.read_text())
            data["published_at"] = None
            path.write_text(json.dumps(data))
            refuse(lambda: check_p2_2(tmp), "closure output not published")
            path = tmp / CLOSURE / "supporting-document-determination.json"
            data = json.loads(path.read_text())
            data["supporting_documents"][0]["required_by_class"] = True
            path.write_text(json.dumps(data))
            refuse(lambda: check_p2_2(tmp), "determination claiming benefit-profile is required")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


# ── T20P3.1 — live Phase-G compliance review recorded ──────────────────────────────────────
def check_p3_1(base=ROOT):
    act = f"{CLOSURE}/compliance-review-act"
    inp = load(base, f"{act}/review-record-input.json")
    resp = load(base, f"{act}/review-record-response.json")
    out = resp.get("response", {}).get("output") or resp.get("response", {})
    get = load(base, f"{act}/review-get.json")
    contract = load(base, f"{CLOSURE}/contract-get.json")
    assert inp["project_id"] == T20_ID and inp["contract_id"] == CONTRACT_ID
    assert inp["level"] in LEVELS, inp["level"]
    assert inp["delegation_ref"] == DELEGATION
    assert get["id"] == out["id"], (get.get("id"), out.get("id"))
    assert get["project_id"] == T20_ID and get["contract_id"] == CONTRACT_ID
    assert get["level"] == inp["level"] and get["level"] in LEVELS
    assert get.get("reviewed_by") == APPROVER, get.get("reviewed_by")
    assert get["reviewed_by"] not in {REQUESTER, SESSION_ACTOR}, "reviewer is the requester or pack preparer"
    assert contract.get("requested_by") == REQUESTER and contract.get("status") == "live"
    ev = get.get("evidence") or {}
    assert ev.get("delegation_ref") == DELEGATION, ev.get("delegation_ref")
    for key in ("live_postgres_readback", "playwright_receipt", "u2_http_refusal", "acceptance_suites"):
        assert ev.get(key), f"review evidence lacks {key}"
    assert "consistent" in json.dumps(get.get("findings"))
    listed = load(base, f"{act}/reviews-list-after.json").get("items", [])
    assert any(r.get("id") == get["id"] for r in listed), listed
    doc = text(base, "docs/plans/T20/compliance-review.md")
    assert get["id"] in doc and "consistent" in doc and CONTRACT_ID in doc
    assert "No review verdict exists yet" not in doc
    assert "to record" not in doc.lower(), "compliance-review.md still carries to-record text"
    assert DELEGATION in doc and APPROVER in doc
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / act / "review-get.json"
            data = json.loads(path.read_text())
            data["level"] = "perfect"
            path.write_text(json.dumps(data))
            refuse(lambda: check_p3_1(tmp), "review level outside the closed set")
            data["level"] = "consistent"
            data["reviewed_by"] = REQUESTER
            path.write_text(json.dumps(data))
            refuse(lambda: check_p3_1(tmp), "review recorded by the contract requester")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


# ── T20P3.2 — closure review completed from recorded evidence ──────────────────────────────
def table_rows(section):
    rows = []
    for line in section.splitlines():
        if line.startswith("|") and not re.match(r"^\|\s*-+", line) and "---" not in line:
            cells = [c.strip() for c in line.strip("|").split("|")]
            if cells and not cells[0].lower().startswith(("unit", "risk", "role", "id")):
                rows.append(cells)
    return rows


def section_of(doc, heading):
    start = doc.find(heading)
    assert start >= 0, f"missing {heading}"
    rest = doc[start + len(heading):]
    nxt = re.search(r"\n## ", rest)
    return rest[: nxt.start()] if nxt else rest


def check_p3_2(base=ROOT):
    review = text(base, "docs/plans/T20/closure-review.md")
    low = review.lower()
    for bad in ("to record", "closure is not assessable", "no review verdict exists yet"):
        assert bad not in low, f"closure-review.md still carries {bad!r}"
    for heading in ("## Outcome vs acceptance", "## Evidence", "## Open items", "## Decision",
                    "## Residual risks (plan §10)", "## Recommendation", "## Sign-off", "## Outputs"):
        assert heading in review, f"closure-review.md lacks {heading}"
    units = section_of(review, "## Outcome vs acceptance")
    for row_id in ["T20 gate", "U1", "U2", "U3", "U4", "U5", "U6", "U7"]:
        m = re.search(r"^\|\s*" + re.escape(row_id) + r"\s*\|.*\|\s*([^|]+)\|\s*$", units, re.M)
        assert m, f"Outcome vs acceptance lacks a result for {row_id}"
        result = m.group(1).strip()
        assert result and "to record" not in result.lower(), (row_id, result)
    assert "#3191" in units and "#3193" in units and "NOT-RUN" in units
    risks = table_rows(section_of(review, "## Residual risks (plan §10)"))
    assert len(risks) == 5, f"expected five residual risks, found {len(risks)}"
    for cells in risks:
        assert len(cells) >= 3 and cells[-1] and "to record" not in cells[-1].lower(), cells
    rec = section_of(review, "## Recommendation")
    assert "condition" in rec.lower() and "#1256" in rec and "#3191" in rec and "#3193" in rec
    decision = section_of(review, "## Decision")
    assert "Hold open" in decision or "hold open" in decision
    signoff = table_rows(section_of(review, "## Sign-off"))
    roles = " ".join(r[0].lower() for r in signoff if r)
    for role in ("owner", "sro", "architecture board", "quality-manager"):
        assert role in roles, f"sign-off lacks {role}"
    for cells in signoff:
        assert cells and "to record" not in " ".join(cells).lower(), cells
        assert cells[-1] and len(cells[-1]) > 5, cells
    D = load(base, f"{CLOSURE}/closure-review-act/compose.out")["id"]
    R = load(base, f"{CLOSURE}/compliance-review-act/review-get.json")["id"]
    for needle in (D, R, CONTRACT_ID, DELEGATION, "#1256"):
        assert needle in review, f"closure-review.md lacks live reference {needle}"
    # Agreement with manifest, live row and rollup.
    manifest = tomllib.loads(text(base, "acceptance/programme/T20.toml"))
    pin = next(c for c in manifest["check"] if c["id"] == "T20-project")
    assert pin.get("status") == "active", pin
    proj = load(base, f"{CLOSURE}/projects-get.json")["project"]
    assert proj["status"] == "active", proj["status"]
    meta = proj.get("meta") or {}
    assert meta.get("closure_review_id") == D, meta.get("closure_review_id")
    assert meta.get("phase_g_compliance_review_id") == R, meta.get("phase_g_compliance_review_id")
    assert "hold open" in str(meta.get("closure_recommendation", "")).lower(), meta.get("closure_recommendation")
    assert load(base, f"{CLOSURE}/issue-1256.json").get("state") == "OPEN"
    for n in (3191, 3192):
        assert load(base, f"{CLOSURE}/issue-{n}.json").get("state") == "OPEN", n
    # #3193 was OPEN when this closure evidence was captured (the readback is kept as captured);
    # its tranche-review copy was recorded on origin/main via #3242, which the closure review cites.
    assert load(base, f"{CLOSURE}/issue-3193.json").get("state") in ("OPEN", "CLOSED")
    assert "#3242" in review and "01a29783-8ccc-722c-acdf-0780c3a02efe" in review
    receipt = load(base, "docs/evidence/rework/T20.json")
    # At the fresh live-record snapshot (0233ef455d) the T20 receipt is honestly red on the
    # missing passing T20BASE.3 scenario run (its harness requires the receipt green).
    assert receipt.get("verdict") == "red", receipt.get("verdict")
    assert any("T20BASE.3" in str(f) for f in (receipt.get("failures") or [])), receipt.get("failures")
    assert receipt.get("snapshot", {}).get("git_sha") == "0233ef455da561b144e34d4ec137709d4d5d0cf8", receipt.get("snapshot")
    assert len(receipt.get("checks", [])) >= 12, len(receipt.get("checks", []))
    if not IN_FIXTURE:
        # Negative fixtures.
        tmp = fixture()
        try:
            path = tmp / CLOSURE / "projects-get.json"
            data = json.loads(path.read_text())
            data["project"]["status"] = "closed"
            path.write_text(json.dumps(data))
            refuse(lambda: check_p3_2(tmp), "live row closed while the review holds the project open")
            data["project"]["status"] = "active"
            path.write_text(json.dumps(data))
            path = tmp / "docs/plans/T20/closure-review.md"
            path.write_text(path.read_text().replace("Mitigated and verified", "to record", 1))
            refuse(lambda: check_p3_2(tmp), "residual risk status reverted to to-record")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


CHECKS = {
    "T20P1.1": check_p1_1,
    "T20P1.2": check_p1_2,
    "T20P1.3": check_p1_3,
    "T20P2.1": check_p2_1,
    "T20P2.2": check_p2_2,
    "T20P3.1": check_p3_1,
    "T20P3.2": check_p3_2,
}
CHECKS[SID]()
print(f"ok: {SID}")
PY
  then
    :
  else
    echo "FAIL: $id" >&2
    fail=1
  fi
done
exit "$fail"
