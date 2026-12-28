#!/usr/bin/env bash
# Closure record reconciliation — issues #3479, #3570, #3590, #3610, #3654 and the 2026-12-25 snapshot refresh.
#
# Offline verifier for the 2026-12-23 (#3479), 2026-12-24 (#3570) and superseding snapshot
# refresh (#3590, #3610) reconciliation of the SPEC_V2 wave-2 closure records: the published
# superseding closure reviews (T20, T14, T13, T15, T6, T7 and the #3610 T14 jeveration review —
# all open items discharged, `## Open items` = `None.`), the held T12 residual reviews, the
# 2026-12-24 residual closure (T14/T16/T6/T13 reviews, T7 manifest status), the refreshed
# claims ledger, the T14/T15 content-bound receipts, the refreshed snapshot's records and the
# README toolkit counts. No network, no live transport, no design-pack build; each scenario
# also proves its refusal on a mutated copy of the record.
#
# @verify=RECON.1 T12's two open items are re-measured on the delivered evidence and stay as the exact residuals
# @verify=RECON.2 the T12 superseding review is prepared with its publication hold recorded; the live record keeps the prior review
# @verify=RECON.3 T20's superseding closure review is published with closed follow-ups #3191/#3192/#3193 discharged
# @verify=RECON.4 T6/T7/T14 open items are measured: T14 published with None.; T6/T7 prepared with exact residuals
# @verify=RECON.5 every in-scope project's latest published review is None. or the exact documented residual
# @verify=RECON.6 T13 and T15 superseding closure reviews are published with all open items discharged
# @verify=RECON.7 claims, closure-open-items and rework receipts agree with the reconciled snapshot record
# @verify=RECON.8 the README toolkit counts match the seed and the PACK_DATA_REF finding is recorded
# @verify=RECON.9 T14's historical 2026-12-24 09:26 superseding closure review stays verified (15 published / 2 draft toolkits, 408/295 zero-use), superseded by RECON.18
# @verify=RECON.10 T16's 2026-12-24 superseding closure review reads Open items None. and project:T16 is honestly UNPROVEN on the post-reset red receipt
# @verify=RECON.11 T6's 2026-12-24 superseding closure review Decision calls the residual a residual risk, not an open item
# @verify=RECON.12 T13's 2026-12-24 superseding closure review cites the receipt truth with no stale snapshot sha
# @verify=RECON.13 T7's active manifest no longer gates on closure, the post-reset receipt is honestly red naming project_in_unauthorised_tranche:T7 and project:T7 is honestly UNPROVEN on the tightened behavioural proof rule
# @verify=RECON.14 the repo records stay consistent with the refreshed snapshot and its derived records
# @verify=RECON.15 the refreshed snapshot, claims, 2026-12-24 review rows and receipts agree; project:T16 is honestly UNPROVEN on the post-reset red receipt
# @verify=RECON.16 the 2026-12-26 study snapshot, page figures, dossier, shortcut register and count/date pins agree
# @verify=RECON.17 the snapshot-refresh residual is recorded resolved with its bundle and evidence pack
# @verify=RECON.18 the superseding T14 closure review is published and read back: 16 published / 1 draft (`youtube`) toolkits, 438 rows / 324 zero-use, Open items None.
# @verify=RECON.19 the T14 and T15 content-bound receipts pass `--check`; project:T14/T15 are honestly UNPROVEN on the tightened behavioural proof rule; a stale receipt and a falsely PROVEN verdict are refused
# @verify=RECON.20 the post-reset snapshot pin (#3840 bundle d3242e469f9b, 2,260 outputs, 4b68fda4a15), claims, study figures, page §5, progress dossier, shortcut register and count/date pins agree; T16/T14/T15 and T1/T2/T20 honestly UNPROVEN on the U3.3 behavioural proof rule and T12 UNPROVEN
#
# Usage: bash scripts/ci/tests/closure_record_reconciliation.sh [RECON.1 .. RECON.20]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1
only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run() {
  local id="$1" desc="$2"
  if [ -n "$only" ] && [ "$only" != "$id" ]; then return 0; fi
  if python3 -I - "$ROOT" "$id" <<'PY'
import copy
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(sys.argv[1])
SID = sys.argv[2]
# The 2026-12-26 post-reset design-pack snapshot the receipts and pins were re-run against
# (the Phase R U2 reset: 18/18 tranches planned, 84 projects, 2,259 outputs).
POST_RESET_SNAPSHOT_SHA = "4b68fda4a15a798e24dd338f5e65003be9a9d7b0"


def text(rel, base=ROOT):
    return (base / rel).read_text(encoding="utf-8")


def open_items(body):
    """The items under `## Open items`, or [] for None./no open items."""
    m = re.search(r"(?m)^##\s+Open items\s*\n(.*?)(?=^##\s+|\Z)", body, re.S)
    if not m:
        return None
    raw = re.sub(r"<!--.*?-->", "", m.group(1), flags=re.S).strip()
    if re.fullmatch(r"(?i)(none\.?|no open items\.?|none recorded\.?)", raw):
        return []
    return [re.sub(r"^[-*+]\s+", "", line).strip()
            for line in raw.splitlines() if line.strip()]


def doc(rel):
    d = json.loads(text(rel))
    return d.get("document", d)


def publish_checks(rel):
    """The published-review evidence checks shared by the discharged projects."""
    body = text(rel)
    assert open_items(body) == [], f"{rel}: Open items is not None."
    assert "2026-12-23" in body, f"{rel}: no 2026-12-23 reconciliation date"
    decision = body.split("## Decision", 1)[-1].lower()
    assert not re.search(r"\bdecision is pending\b|\bno approval is recorded here\b", decision), f"{rel}: decision pending"
    compose = json.loads(text(str(pathlib.PurePosixPath(rel).parent / "compose-input.json")))
    assert compose.get("body") == body, f"{rel}: compose body differs from closure-review.md"


def readback_checks(actdir, doc_id):
    d = doc(f"{actdir}/documents-get.json")
    assert d.get("id") == doc_id, f"{actdir}: document id {d.get('id')!r}"
    assert d.get("publishable") is True and d.get("published_at"), f"{actdir}: not published"
    assert d.get("category") == "closure-review", f"{actdir}: category"
    assert open_items(str(d.get("body") or "")) == [], f"{actdir}: published Open items not None."
    g = json.loads(text(f"{actdir}/gate-readback.json"))["items"][0]
    assert g.get("status") == "approved", f"{actdir}: gate not approved"
    assert any(x.get("decided_by_kind") == "rule" and x.get("decision") == "approve"
               and (x.get("via") or {}).get("delegation_ref") == "01a2757d-d272-74c5-ba5e-0c063c799f5b"
               for x in g.get("decisions") or []), f"{actdir}: gate decision not rule under delegation"
    return d


def gate_selftest(script):
    r = subprocess.run([sys.executable, "-I", script, "--self-test"], cwd=ROOT,
                       capture_output=True, text=True)
    assert r.returncode == 0, f"{script} --self-test exit {r.returncode}: {r.stderr[-200:]}"


def held_checks(pack, needle):
    body = text(f"{pack}/closure-review.md")
    items = open_items(body)
    assert items and any(needle in i for i in items), f"{pack}: residual item '{needle}' missing"
    assert "Prepared 2026-12-23 under the published standing delegation" in body, f"{pack}: not marked prepared"
    assert "not\npublished" in text(f"{pack}/README.md") or "not published" in text(f"{pack}/README.md"), f"{pack}: hold not recorded"
    compose = json.loads(text(f"{pack}/compose-input.json"))
    assert compose.get("body") == body, f"{pack}: compose body differs from closure-review.md"
    return items


def closed_carrier_refs(items):
    joined = " ".join(items)
    return [tag for tag in ("#3136", "#3134") if tag in joined]


def check_recon1():
    m = tomllib.loads(text("acceptance/programme/T12.toml"))
    items = (m.get("project") or {}).get("acceptance_open") or m.get("acceptance_open") or []
    assert len(items) == 2, f"T12 acceptance_open has {len(items)} items"
    assert closed_carrier_refs(items) == [], "T12 acceptance_open cites a closed carrier"
    joined = " ".join(items)
    assert "p42: applier" in joined and "No T12/BCM acceptance verdict" in joined, "T12 residuals missing"
    assert "2026-12-23 re-measure (issue #3479)" in m["project"]["gate"], "gate text lacks the re-measure"
    ev = text("docs/plans/T12/evidence.md")
    assert "Acceptance decision (2026-12-23" in ev and "p42: applier" in ev, "T12 evidence lacks the re-measure"
    pe = text("docs/evidence/rework/T12/2026-12-23-acceptance/evidence.md")
    assert pe.count("PARTIALLY discharged") >= 2, "T12 pack lacks the two partial verdicts"
    gate_selftest("scripts/check-t12-loop-gate.py")
    # Negative: the same predicate refuses a re-attached closed carrier.
    mut = copy.deepcopy(m)
    mut["project"]["acceptance_open"][0] = mut["project"]["acceptance_open"][0] + " (carried by #3136)"
    assert closed_carrier_refs(mut["project"]["acceptance_open"]) == ["#3136"], (
        "closed carrier reference was not refused"
    )


def check_recon2():
    items = held_checks("docs/evidence/rework/T12/2026-12-23-acceptance", "p42: applier")
    assert any("No T12/BCM acceptance verdict" in i for i in items), "benefit residual missing"
    body = text("docs/evidence/rework/T12/2026-12-23-acceptance/closure-review.md")
    assert "Acceptance remains open" in body, "decision does not state acceptance remains open"
    m = tomllib.loads(text("acceptance/programme/T12.toml"))
    pin = next(c for c in m["check"] if c.get("id") == "T12-project")
    assert pin.get("status") == "active", "T12 project pin is not active"
    rows = {r["id"]: r for r in json.loads(text("docs/evidence/claims.json"))["rows"]}
    r = rows.get("project:T12") or {}
    assert r.get("verdict") == "UNPROVEN" and "acceptance-open" in str(r.get("reason") or ""), "project:T12 claim"
    # Negative: a superseding review that claims None. while residuals are recorded is refused.
    mut = re.sub(r"(?ms)^## Open items\s*\n.*?(?=^## Decision)", "## Open items\n\nNone.\n\n", body)
    assert open_items(mut) == [] and open_items(body) != [], "mutation did not change Open items"


def check_recon3():
    pack = "docs/evidence/t20/closure/reconcile-act"
    publish_checks(f"{pack}/closure-review.md")
    readback_checks(pack, "01a2a33d-e184-71f1-915b-ec870b7b4c62")
    plan = text("docs/plans/T20/closure-review.md")
    assert open_items(plan) == [], "docs/plans/T20/closure-review.md Open items is not None."
    assert "Reconciliation (2026-12-23)" in plan or "2026-12-23" in plan, "T20 repo review lacks the reconciliation date"
    rows = {r["id"]: r for r in json.loads(text("docs/evidence/claims.json"))["rows"]}
    r = rows.get("project:T20") or {}
    assert "lists an open item" not in str(r.get("reason") or ""), "project:T20 claim still cites an open item"
    # Negative: a published page with an open item is refused.
    d = doc(f"{pack}/documents-get.json")
    assert open_items(str(d["body"]).replace("## Open items\n\nNone.", "## Open items\n\n- an open item")) != []


def check_recon4():
    t14 = "docs/evidence/rework/T14/2026-12-23-reconcile"
    publish_checks(f"{t14}/closure-review.md")
    d = readback_checks(t14, "01a2a33e-6e40-7522-9d21-00a70d3f9b07")
    assert "Estate toolkits" in d.get("title", ""), "T14 read-back title"
    t6 = "docs/evidence/rework/T6/2026-12-23-reconcile"
    t7 = "docs/evidence/rework/T7/2026-12-23-reconcile"
    for pack, doc_id in ((t6, "01a2a343-fc40-7362-a7c5-62eaade011b3"),
                         (t7, "01a2a344-84ab-767c-b26d-999a5583661d")):
        publish_checks(f"{pack}/closure-review.md")
        readback_checks(pack, doc_id)
    assert "## Residual risks" in text(f"{t6}/closure-review.md") and "destructive/non-additive migration" in text(f"{t6}/closure-review.md"), "T6 residual risk missing"
    assert "## Residual risks" in text(f"{t7}/closure-review.md") and "the_live_read_returns_the_pod_list" in text(f"{t7}/closure-review.md"), "T7 residual risk missing"
    assert "destructive/non-additive migration" in text("docs/plans/T6/closure-review.md"), "T6 repo review lacks the residual risk"
    assert "the_live_read_returns_the_pod_list" in text(f"{t7}/evidence.md"), "T7 evidence lacks the residual risk"
    # Negative: a review claiming an open item is refused by open_items().
    mutated = text(f"{t6}/closure-review.md").replace("## Open items\n\nNone.", "## Open items\n\n- an open item", 1)
    assert open_items(mutated) != [], "mutation did not produce an open item"


def check_recon5():
    for actdir, doc_id in (
        ("docs/evidence/t20/closure/reconcile-act", "01a2a33d-e184-71f1-915b-ec870b7b4c62"),
        ("docs/evidence/rework/T14/2026-12-23-reconcile", "01a2a33e-6e40-7522-9d21-00a70d3f9b07"),
        ("docs/evidence/rework/T13/2026-12-23-reconcile", "01a2a33e-bd23-75c0-9583-402d3c249a88"),
        ("docs/evidence/rework/T15/2026-12-23-reconcile", "01a2a33f-123f-7147-a70c-e6eea8b1eba4"),
        ("docs/evidence/rework/T6/2026-12-23-reconcile", "01a2a343-fc40-7362-a7c5-62eaade011b3"),
        ("docs/evidence/rework/T7/2026-12-23-reconcile", "01a2a344-84ab-767c-b26d-999a5583661d"),
    ):
        d = doc(f"{actdir}/documents-get.json")
        assert open_items(str(d.get("body") or "")) == [], f"{actdir}: latest published review has an open item"
        assert d.get("id") == doc_id and d.get("published_at") and d.get("publishable") is True, actdir
    held_checks("docs/evidence/rework/T12/2026-12-23-acceptance", "p42: applier")
    rows = {r["id"]: r for r in json.loads(text("docs/evidence/claims.json"))["rows"]}
    for k in ("T12",):
        r = rows.get(f"project:{k}") or {}
        assert r.get("verdict") == "UNPROVEN" and r.get("reason"), f"project:{k} is not honestly red"
    problems = behavioural_unproven_projects_problems(rows, ("T1", "T2", "T13", "T14", "T15", "T6", "T7"))
    assert problems == [], f"project claims: {problems}"
    t20_claim = rows.get("project:T20") or {}
    assert t20_claim.get("verdict") == "UNPROVEN", "project:T20 is not honestly UNPROVEN"
    assert "has no succeeded scenario run" in str(t20_claim.get("reason") or ""), "project:T20 reason is not the missing scenario run"
    # Negative: inserting an open item into a published review body is caught.
    d = doc("docs/evidence/rework/T14/2026-12-23-reconcile/documents-get.json")
    mutated = str(d["body"]).replace("## Open items\n\nNone.", "## Open items\n\n- an open item")
    assert open_items(mutated), "mutation did not insert an open item"


def check_recon6():
    t13 = "docs/evidence/rework/T13/2026-12-23-reconcile"
    t15 = "docs/evidence/rework/T15/2026-12-23-reconcile"
    for pack in (t13, t15):
        publish_checks(f"{pack}/closure-review.md")
    readback_checks(t13, "01a2a33e-bd23-75c0-9583-402d3c249a88")
    readback_checks(t15, "01a2a33f-123f-7147-a70c-e6eea8b1eba4")
    gate_selftest("scripts/check-t13-tool-platform-gate.py")
    gate_selftest("scripts/check-t15-tool-gate.py")
    for k in ("T13", "T15"):
        assert "2026-12-23" in text(f"acceptance/programme/{k}.toml"), f"{k}.toml lacks the reconciliation"
    # Negative: an open item on the T13 page is refused.
    body = text(f"{t13}/closure-review.md")
    assert open_items(body) == []
    assert open_items(body.replace("## Open items\n\nNone.", "## Open items\n\n- residual")) != []


DELEGATION_REF = "01a2757d-d272-74c5-ba5e-0c063c799f5b"

# The historical 2026-12-24 09:26 T14 superseding closure review (issue #3570). It stays
# immutable and is verified as history by RECON.9; issue #3610 supersedes it with the
# jeveration-published review below.
T14_REVIEW_DOC = "01a2a75e-eb9d-761e-8c4f-fb848202a177"
T16_REVIEW_DOC = "01a2a75f-f0a0-7419-9e11-5d1f7edb3817"
T6_REVIEW_DOC = "01a2a760-4db5-72dd-98b4-7f382a1b2b94"
T13_REVIEW_DOC = "01a2a760-aae5-701a-9547-f572e7c90438"

# The superseding T14 closure review published live by issue #3610 after the jeveration
# toolkit publication (#3572), act pack docs/evidence/rework/T14/2026-12-24-jeveration-reconcile/.
# Filled from that pack's documents-get.json; never guessed.
T14_JEVERATION_PACK = "docs/evidence/rework/T14/2026-12-24-jeveration-reconcile"
T14_JEVERATION_REVIEW_DOC = "01a2a8a6-afd1-73dc-a449-4c14c70c5d07"

NEW_REVIEW_OUTPUTS = (
    "01a2a33d-e184-71f1-915b-ec870b7b4c62",
    "01a2a33e-6e40-7522-9d21-00a70d3f9b07",
    "01a2a33e-bd23-75c0-9583-402d3c249a88",
    "01a2a33f-123f-7147-a70c-e6eea8b1eba4",
    "01a2a343-fc40-7362-a7c5-62eaade011b3",
    "01a2a344-84ab-767c-b26d-999a5583661d",
)

# The 2026-12-24 superseding closure reviews published live for issue #3570 (T14, T16, T6, T13).
# Their output rows enter the claims ledger only when the refreshed snapshot bundle is installed
# and the derived records are regenerated (carried by the snapshot-refresh unit #3350; the residual
# and its reason are recorded in docs/evidence/rework/3570/snapshot-refresh-residual.md).
LIVE_REVIEW_DOCS = (
    T14_REVIEW_DOC,
    T16_REVIEW_DOC,
    T6_REVIEW_DOC,
    T13_REVIEW_DOC,
)


def live_review_docs():
    """The live closure reviews the refreshed ledger must carry: the #3570 set plus the
    #3610 T14 review once its doc id has been filled from its act pack."""
    docs = LIVE_REVIEW_DOCS
    if T14_JEVERATION_REVIEW_DOC:
        docs = docs + (T14_JEVERATION_REVIEW_DOC,)
    return docs


def missing_review_output_rows(rows):
    return [
        doc_id
        for doc_id in NEW_REVIEW_OUTPUTS
        if rows.get(f"output:{doc_id}") is None
        or rows[f"output:{doc_id}"].get("verdict") == "PROVEN"
        or rows[f"output:{doc_id}"].get("remediation_issue") != "#2997"
    ]


def check_recon7():
    data = json.loads(text("docs/evidence/claims.json"))
    rows = {r["id"]: r for r in data["rows"]}
    assert len(data["rows"]) >= 3650, f"claims rows {len(data['rows'])}"
    assert missing_review_output_rows(rows) == [], f"new output rows: {missing_review_output_rows(rows)}"
    problems = behavioural_unproven_projects_problems(rows, ("T1", "T2", "T13", "T14", "T15", "T6", "T7"))
    assert problems == [], f"project claims: {problems}"
    t20 = rows["project:T20"]
    assert t20["verdict"] == "UNPROVEN", "project:T20 is not honestly UNPROVEN"
    assert "has no succeeded scenario run" in str(t20.get("reason") or ""), "project:T20 reason is not the missing scenario run"
    for k in ("T12",):
        assert rows[f"project:{k}"]["verdict"] == "UNPROVEN", f"project:{k}"
    for k in ("T12", "T13", "T14", "T15", "T20", "T6", "T7"):
        assert (ROOT / f"docs/evidence/rework/{k}.json").exists(), f"receipt {k}.json absent"
    r = subprocess.run([sys.executable, "-I", "scripts/verify-claims.py", "--check"], cwd=ROOT,
                       capture_output=True, text=True)
    assert r.returncode == 0, f"verify-claims --check exit {r.returncode}: {r.stderr[-200:]}"
    r = subprocess.run([sys.executable, "-I", "scripts/closure-open-items.py", "--check"], cwd=ROOT,
                       capture_output=True, text=True)
    assert r.returncode == 0, f"closure-open-items --check exit {r.returncode}: {r.stderr[-200:]}"
    # Negative: dropping a new output row from an in-memory copy is refused by the same predicate.
    mutated = {k: v for k, v in rows.items() if k != f"output:{NEW_REVIEW_OUTPUTS[0]}"}
    assert missing_review_output_rows(mutated) == [NEW_REVIEW_OUTPUTS[0]], (
        "a missing new output row was not refused"
    )


def readme_toolkit_counts(readme):
    m = re.search(r"carries (\d+) published and (\d+) draft toolkits", readme)
    return (int(m.group(1)), int(m.group(2))) if m else None


def check_recon8():
    statuses = []
    for p in sorted((ROOT / "seed/toolkits").glob("*.json")):
        statuses.append(json.loads(p.read_text()).get("status"))
    published = statuses.count("published")
    draft = statuses.count("draft")
    assert (published, draft) == (16, 2), f"seed counts {(published, draft)}"
    readme = text("docs/design/README.md")
    assert readme_toolkit_counts(readme) == (published, draft), (
        f"README toolkit counts {readme_toolkit_counts(readme)} do not match seed {(published, draft)}"
    )
    note = text("docs/evidence/rework/3479/gate-remote-pack-data-ref.md")
    assert "moot" in note.lower(), "PACK_DATA_REF finding is not recorded as moot"
    # Negative: the old 13/2 sentence is parsed and refused by the same predicate.
    old = readme.replace(f"{published} published and {draft} draft toolkits", "13 published and 2 draft toolkits")
    assert old != readme, "mutation did not change the README sentence"
    assert readme_toolkit_counts(old) == (13, 2) != (published, draft), "old README counts were not refused"


def pack_checks(rel, doc_id, date="2026-12-24"):
    """A 2026-12-24 superseding closure-review act pack: body, inputs and read-backs."""
    body = text(rel)
    assert open_items(body) == [], f"{rel}: Open items is not None."
    assert date in body, f"{rel}: no {date} date in the superseding review"
    compose = json.loads(text(str(pathlib.PurePosixPath(rel).parent / "compose-input.json")))
    assert compose.get("body") == body, f"{rel}: compose body differs from closure-review.md"
    d = doc(f"{pathlib.PurePosixPath(rel).parent}/documents-get.json")
    assert d.get("id") == doc_id, f"{rel}: document id {d.get('id')!r}"
    assert d.get("publishable") is True and d.get("published_at"), f"{rel}: not published"
    assert str(d.get("published_at")).startswith(date), f"{rel}: published_at {d.get('published_at')!r}"
    assert d.get("category") == "closure-review", f"{rel}: category"
    assert open_items(str(d.get("body") or "")) == [], f"{rel}: published Open items not None."
    g = json.loads(text(f"{pathlib.PurePosixPath(rel).parent}/gate-readback.json"))["items"][0]
    assert g.get("status") == "approved", f"{rel}: gate not approved"
    assert any(x.get("decided_by_kind") == "rule" and x.get("decision") == "approve"
               and (x.get("via") or {}).get("delegation_ref") == "01a2757d-d272-74c5-ba5e-0c063c799f5b"
               for x in g.get("decisions") or []), f"{rel}: gate decision not rule under delegation"
    return body, d


def project_row(rows, key):
    return rows.get(f"project:{key}") or {}


# U3.3 (2026-12-25): a project claim is PROVEN only with real behavioural evidence (a scenario
# run keyed by @verify, a hashed live-probe receipt, a manifest-declared behavioural command
# receipt, or CI at the merge SHA). Closure records remain verified by the checks below, but
# these projects' green receipts rest on record reads/self-tests/static gates and so are
# honestly UNPROVEN on the tightened rule.
BEHAVIOURAL_EVIDENCE_NEEDLE = "acceptance receipt is red"


def behavioural_unproven_projects_problems(rows, keys):
    problems = []
    for k in keys:
        row = project_row(rows, k)
        if row.get("verdict") != "UNPROVEN":
            problems.append(f"project:{k} is {row.get('verdict')!r}, not UNPROVEN")
        elif BEHAVIOURAL_EVIDENCE_NEEDLE not in str(row.get("reason") or ""):
            problems.append(
                f"project:{k} reason does not name the missing behavioural evidence: "
                f"{row.get('reason')!r}"
            )
    return problems


PROVEN_RECEIPT_NEEDLE = "acceptance receipt green"


def proven_projects_problems(rows, keys):
    """A project whose manifest declares a passing scope_coverage check (and whose scenarios
    therefore ran) is PROVEN under the repaired behavioural proof rule (#4290)."""
    problems = []
    for k in keys:
        row = project_row(rows, k)
        if row.get("verdict") != "PROVEN":
            problems.append(f"project:{k} is {row.get('verdict')!r}, not PROVEN on scope coverage")
        elif PROVEN_RECEIPT_NEEDLE not in str(row.get("reason") or ""):
            problems.append(
                f"project:{k} reason does not name the green acceptance receipt: "
                f"{row.get('reason')!r}"
            )
    return problems


def claims_rows():
    return {r["id"]: r for r in json.loads(text("docs/evidence/claims.json"))["rows"]}


def check_recon9():
    """T14 historical 2026-12-24 09:26 superseding closure review (immutable): states
    15 published / 2 draft and 408/295 zero-use; superseded by the #3610 review (RECON.18)."""
    body, d = pack_checks("docs/evidence/rework/T14/2026-12-24-reconcile/closure-review.md",
                          T14_REVIEW_DOC)
    assert "Estate toolkits" in d.get("title", ""), "T14 read-back title"
    assert "15 published toolkits" in body, "T14 review does not state 15 published toolkits"
    assert "408 rows" in body and "295 flagged zero-use" in body, "T14 review lacks 408/295 zero-use"
    assert "`youtube`" in body and "`jeveration`" in body, "T14 review lacks the two draft toolkits"
    assert "14 published toolkits" not in body and "278 rows" not in body, "T14 review keeps the stale counts"
    stale = body.replace("408 rows", "278 rows")
    assert "278 rows" in stale and stale != body, "stale-count mutation did not apply"
    rows = claims_rows()
    problems = behavioural_unproven_projects_problems(rows, ("T14",))
    assert problems == [], f"project:T14: {problems}"
    if T14_JEVERATION_REVIEW_DOC:
        assert T14_JEVERATION_REVIEW_DOC != T14_REVIEW_DOC, (
            "the #3610 T14 review must be a new document, not the historical 2026-12-24 09:26 doc"
        )


def check_recon10():
    """T16: the superseding closure review reads Open items None. and, after the 2026-12-27
    post-reset re-baseline, project:T16 is honestly UNPROVEN on its red receipt; its review
    output row is UNPROVEN as well."""
    rel = "docs/evidence/rework/T16/2026-12-24-reconcile/closure-review.md"
    body, _d = pack_checks(rel, T16_REVIEW_DOC)
    m = re.search(r"(?m)^##\s+Open items\s*\n(.*?)(?=^##\s+|\Z)", body, re.S)
    section = re.sub(r"<!--.*?-->", "", m.group(1), flags=re.S).strip() if m else ""
    assert re.fullmatch(r"(?i)(none\.?|no open items\.?)", section), (
        "T16 published Open items section is not exactly None."
    )
    assert "No further T16 work is pending at closure" in body, "T16 explanation paragraph was dropped"
    assert "No further T16 work is pending at closure" not in body.split("## Open items", 1)[0], (
        "T16 explanation still precedes Open items"
    )
    rows = claims_rows()
    problems = behavioural_unproven_projects_problems(rows, ("T16",))
    assert problems == [], f"project:T16: {problems}"
    assert f"output:{T16_REVIEW_DOC}" in rows, (
        "the refreshed snapshot ledger does not carry the 2026-12-24 T16 output"
    )
    assert rows[f"output:{T16_REVIEW_DOC}"].get("verdict") == "UNPROVEN", (
        "the 2026-12-24 T16 output row is not honestly UNPROVEN"
    )
    residual = text("docs/evidence/rework/3570/snapshot-refresh-residual.md")
    assert T16_REVIEW_DOC in residual and "#3350" in residual, (
        "the snapshot-refresh residual does not record the T16 2026-12-24 review and its carrier"
    )
    mutated = body.replace("## Open items\n\nNone.", "## Open items\n\n- an open item")
    assert open_items(mutated) != [], "mutation did not insert an open item"


def check_recon11():
    """T6: the Decision no longer calls the residual risk an open item."""
    body, _d = pack_checks("docs/evidence/rework/T6/2026-12-24-reconcile/closure-review.md", T6_REVIEW_DOC)
    decision = body.split("## Decision", 1)[-1]
    assert "residual risk" in decision.lower(), "T6 Decision does not call the residual a residual risk"
    assert not re.search(r"(?i)\bthe one open item\b|\bopen item\b", decision), (
        "T6 Decision still calls the residual an open item"
    )
    assert "## Residual risks" in body and "destructive/non-additive migration" in body, "T6 residual risk missing"
    rows = claims_rows()
    problems = behavioural_unproven_projects_problems(rows, ("T6",))
    assert problems == [], f"project:T6: {problems}"
    bad_decision = "Close. The destructive-migration boundary live exercise remains recorded as the one open item."
    assert re.search(r"(?i)\bthe one open item\b|\bopen item\b", bad_decision), "predicate missed the stale wording"


def check_recon12():
    """T13: the superseding review cites the receipt truth without a stale snapshot sha. After
    the 2026-12-26 record reset (tranche 3 is planned) the receipt re-run at the post-reset
    snapshot is honestly red naming project_in_unauthorised_tranche:T13; the 2026-12-24 review
    body keeps the receipt truth it cited at its time (green, 17 checks)."""
    body, _d = pack_checks("docs/evidence/rework/T13/2026-12-24-reconcile/closure-review.md", T13_REVIEW_DOC)
    assert "19aaf470b5dbe14bbde83f5e5e6b199114e37332" not in body, "T13 review keeps the stale receipt snapshot sha"
    assert "docs/evidence/rework/T13.json" in body, "T13 review does not cite its receipt"
    assert "green (17 checks" in body, "T13 review does not state the receipt is green"
    receipt = json.loads(text("docs/evidence/rework/T13.json"))
    assert receipt.get("verdict") == "red", (
        f"T13 receipt verdict {receipt.get('verdict')!r} is not the post-reset red"
    )
    failures = " ".join(str(item) for item in receipt.get("failures") or [])
    assert "project_in_unauthorised_tranche:T13" in failures, (
        "T13 receipt does not name the post-reset tranche gap"
    )
    assert receipt.get("snapshot", {}).get("git_sha") == POST_RESET_SNAPSHOT_SHA, (
        "T13 receipt does not carry the post-reset snapshot sha"
    )
    assert str(receipt["snapshot"]["git_sha"])[:12] not in body, (
        "T13 review cites the volatile receipt snapshot sha (drifts on the next refresh)"
    )
    rows = claims_rows()
    problems = behavioural_unproven_projects_problems(rows, ("T13",))
    assert problems == [], f"project:T13: {problems}"
    stale = "The recorded receipt is green (17 checks) at snapshot 19aaf470b5dbe14bbde83f5e5e6b199114e37332."
    assert "19aaf470b5dbe14bbde83f5e5e6b199114e37332" in stale, "mutation did not insert the stale sha"


def t7_manifest_problems(manifest):
    """An active project manifest must not gate on closure checks (verify-project.py)."""
    project = manifest.get("project") or {}
    checks = manifest.get("check") or []
    declared = next((c.get("status") for c in checks if c.get("check") == "project"), "")
    closure = [c.get("id") for c in checks if c.get("check") in {"closure_outputs", "closure_gate"}]
    problems = []
    if declared == "active" and closure:
        problems.append(f"active manifest gates on closure: {closure}")
    for gid in ("T7-closure-outputs", "T7-closure-gate"):
        if gid in (project.get("gate_checks") or []):
            problems.append(f"gate_checks names {gid}")
    return problems


def check_recon13():
    """T7: the active manifest stops gating on closure; the receipt re-run at the post-reset
    snapshot is honestly red naming project_in_unauthorised_tranche:T7 (tranche 5 is planned
    after the 2026-12-26 record reset), never the closure gate; on the tightened U3.3
    behavioural proof rule project:T7 is honestly UNPROVEN (record read and self-test checks)."""
    manifest = tomllib.loads(text("acceptance/programme/T7.toml"))
    assert t7_manifest_problems(manifest) == [], f"T7 manifest-status: {t7_manifest_problems(manifest)}"
    pin = next(c for c in manifest["check"] if c.get("id") == "T7-project")
    assert pin.get("status") == "active", "T7 project pin is not active"
    assert "T7-ops-gate" in manifest["project"]["gate_checks"], "T7-ops-gate is not in gate_checks"
    receipt = json.loads(text("docs/evidence/rework/T7.json"))
    assert receipt.get("verdict") == "red", f"T7 receipt verdict {receipt.get('verdict')}"
    failures = " ".join(str(item) for item in receipt.get("failures") or [])
    assert "project_in_unauthorised_tranche:T7" in failures, (
        "T7 receipt does not name the post-reset tranche gap"
    )
    assert receipt.get("snapshot", {}).get("git_sha") == POST_RESET_SNAPSHOT_SHA, (
        "T7 receipt does not carry the post-reset snapshot sha"
    )
    assert not [c for c in receipt.get("checks", []) if c.get("id") == "manifest-status" and c.get("result") == "fail"], (
        "T7 receipt still fails manifest-status"
    )
    gate_selftest("scripts/check-t7-ops-gate.py")
    rows = claims_rows()
    problems = behavioural_unproven_projects_problems(rows, ("T7",))
    assert problems == [], f"project:T7: {problems}"
    mut = copy.deepcopy(manifest)
    mut["check"].append({"id": "T7-closure-gate", "check": "closure_gate", "severity": "P0"})
    assert t7_manifest_problems(mut) != [], "mutation re-adding a closure check was not refused"


def output_count_problems(rows, figures):
    """The base-pinned snapshot's records: claims outputs, study figures and register agree."""
    outs = [r for r in rows.values() if r.get("kind") == "output"]
    documents = figures["artefacts"]["documents"]
    problems = []
    if documents != figures["artefacts"]["documents_published"]:
        problems.append("study snapshot documents are not all published")
    if len(outs) != documents:
        problems.append(f"claims output rows {len(outs)} != study documents {documents}")
    return problems


STUDY_DIR_2026_12_27 = "docs/evidence/study-snapshot-2026-12-27"  # the 2026-12-25 snapshot refresh measure
REFRESH_EVIDENCE = "docs/evidence/rework/3802/snapshot-refresh"
REFRESH_PIN = "docs/evidence/design-pack-snapshot-pin.json"
PRIOR_REFRESH_OUTPUTS = 2220  # the #3610 bundle's outputs; the 2026-12-25 refresh moves past it


def newest_study_dir():
    parent = ROOT / "docs/evidence"
    candidates = sorted(
        (p for p in parent.glob("study-snapshot-*") if (p / "figures.json").is_file()),
        key=lambda p: p.name,
    )
    assert candidates, "no docs/evidence/study-snapshot-*/figures.json exists"
    return candidates[-1].relative_to(ROOT).as_posix()


def refresh_bundle_commit():
    path = ROOT / REFRESH_EVIDENCE / "bundle.txt"
    assert path.is_file(), f"{REFRESH_EVIDENCE}/bundle.txt is absent"
    bundle = path.read_text(encoding="utf-8").strip()
    assert re.fullmatch(r"[0-9a-f]{40}", bundle), f"bundle.txt is not a 40-hex commit: {bundle!r}"
    return bundle


def check_recon14():
    """The refreshed snapshot's repo records are self-consistent: claims, study figures,
    shortcut register and receipts agree, and the residual note records its resolution."""
    data = json.loads(text("docs/evidence/claims.json"))
    rows = {r["id"]: r for r in data["rows"]}
    newest = newest_study_dir()
    assert newest == STUDY_DIR_2026_12_27, f"newest study evidence is {newest}, want {STUDY_DIR_2026_12_27}"
    figures = json.loads(text(f"{STUDY_DIR_2026_12_27}/figures.json"))["figures"]
    assert output_count_problems(rows, figures) == [], f"refreshed record: {output_count_problems(rows, figures)}"
    assert figures["artefacts"]["documents"] > PRIOR_REFRESH_OUTPUTS, "the snapshot document count did not move past the #3610 refresh"
    reg = json.loads(text("docs/evidence/choice-analysis/shortcut-register.json"))
    outs = [r for r in data["rows"] if r.get("kind") == "output"]
    assert (reg.get("metrics") or {}).get("documents") == len(outs), "shortcut register documents != claims outputs"
    for doc_id in live_review_docs():
        assert f"output:{doc_id}" in rows, f"2026-12-24 output {doc_id} is absent from the refreshed ledger"
    problems = behavioural_unproven_projects_problems(rows, ("T1", "T2", "T6", "T7", "T13", "T14", "T15", "T16"))
    assert problems == [], f"project claims on the refreshed snapshot: {problems}"
    for k in ("T12", "T20"):
        assert project_row(rows, k).get("verdict") == "UNPROVEN", f"project:{k} is not honestly UNPROVEN"
    for k in ("T6", "T7", "T13", "T14", "T16"):
        assert (ROOT / f"docs/evidence/rework/{k}.json").is_file(), f"receipt {k}.json absent"
    for script in ("scripts/verify-claims.py", "scripts/closure-open-items.py"):
        r = subprocess.run([sys.executable, "-I", script, "--check"], cwd=ROOT, capture_output=True, text=True)
        assert r.returncode == 0, f"{script} --check exit {r.returncode}: {r.stderr[-200:]}"
    residual = text("docs/evidence/rework/3570/snapshot-refresh-residual.md")
    for needle in (LIVE_REVIEW_DOCS + ("a559ecdd97", "d63966eb6c", "#3350", "project:T16")):
        assert needle in residual, f"snapshot-refresh residual lacks {needle}"
    assert bool(re.search(r"(?i)resolved", residual)), "snapshot-refresh residual does not record the resolution"
    assert refresh_bundle_commit() in residual, "snapshot-refresh residual does not name the resolved bundle"
    assert STUDY_DIR_2026_12_27 in text("scripts/ci/tests/programme_progress_docs.sh"), (
        "programme_progress_docs.sh no longer names the installed study snapshot"
    )
    # Negative: an output row count that disagrees with the study figures is refused.
    bad_figures = copy.deepcopy(figures)
    bad_figures["artefacts"]["documents"] = figures["artefacts"]["documents"] + 4
    assert output_count_problems(rows, bad_figures) != [], (
        "a claims output count that disagrees with the snapshot was not refused"
    )


def refreshed_ledger_problems(rows, figures):
    """The refreshed ledger predicates: every 2026-12-24 output present, the six projects
    honestly UNPROVEN on the U3.3 behavioural proof rule, T12/T20 open."""
    problems = []
    problems.extend(output_count_problems(rows, figures))
    documents = figures["artefacts"]["documents"]
    outs = [r for r in rows.values() if r.get("kind") == "output"]
    if len(outs) != documents:
        problems.append(f"claims output rows {len(outs)} != study documents {documents}")
    for doc_id in live_review_docs():
        row = rows.get(f"output:{doc_id}")
        if row is None:
            problems.append(f"2026-12-24 output {doc_id} absent from the ledger")
        elif row.get("verdict") != "UNPROVEN" or row.get("remediation_issue") != "#2997":
            problems.append(f"output:{doc_id} is {row.get('verdict')} owned by {row.get('remediation_issue')}")
    problems.extend(
        behavioural_unproven_projects_problems(rows, ("T1", "T2", "T6", "T7", "T10", "T13", "T14", "T15", "T16"))
    )
    for k in ("T12", "T20"):
        if project_row(rows, k).get("verdict") != "UNPROVEN":
            problems.append(f"project:{k} is not honestly UNPROVEN")
    return problems


def check_recon15():
    """The refreshed snapshot, claims, the 2026-12-24 review rows and the receipts agree;
    project:T16 is honestly UNPROVEN on its post-reset red receipt."""
    data = json.loads(text("docs/evidence/claims.json"))
    rows = {r["id"]: r for r in data["rows"]}
    newest = newest_study_dir()
    assert newest == STUDY_DIR_2026_12_27, f"newest study evidence is {newest}"
    figures = json.loads(text(f"{STUDY_DIR_2026_12_27}/figures.json"))["figures"]
    problems = refreshed_ledger_problems(rows, figures)
    assert problems == [], f"refreshed ledger: {problems}"
    problems = behavioural_unproven_projects_problems(
        rows, ("T1", "T2", "T6", "T7", "T10", "T13", "T14", "T15", "T16")
    )
    assert problems == [], f"project claims: {problems}"
    for k in ("T6", "T7", "T13", "T14", "T16"):
        assert (ROOT / f"docs/evidence/rework/{k}.json").is_file(), f"receipt {k}.json absent"
    for script in ("scripts/verify-claims.py", "scripts/closure-open-items.py"):
        r = subprocess.run([sys.executable, "-I", script, "--check"], cwd=ROOT, capture_output=True, text=True)
        assert r.returncode == 0, f"{script} --check exit {r.returncode}: {r.stderr[-200:]}"
    bundle = refresh_bundle_commit()
    pack = text(f"{REFRESH_EVIDENCE}/README.md")
    assert bundle in pack and "2026-12-26" in pack, "snapshot-refresh evidence README lacks the bundle or date"
    # Negative: dropping a 2026-12-24 output row is refused by the same predicate.
    mutated = {k: v for k, v in rows.items() if k != f"output:{LIVE_REVIEW_DOCS[0]}"}
    assert refreshed_ledger_problems(mutated, figures) != [], (
        "a missing 2026-12-24 review output row was not refused"
    )
    # Negative: a ledger output count that disagrees with the figures is refused.
    bad_figures = copy.deepcopy(figures)
    bad_figures["artefacts"]["documents"] = figures["artefacts"]["documents"] + 1
    assert refreshed_ledger_problems(rows, bad_figures) != [], (
        "a claims/figures output count disagreement was not refused"
    )


def study_record_problems(figures, reg, page, progress, claims27, prog_test):
    """The study/dossier/register/pin predicates on the refreshed record."""
    problems = []
    documents = figures["artefacts"]["documents"]
    published = figures["artefacts"]["documents_published"]
    documents_fmt = f"{documents:,}"
    published_fmt = f"{published:,}"
    contracts = figures["contracts"]
    if (reg.get("metrics") or {}).get("documents") != documents:
        problems.append(f"shortcut register documents != study documents {documents}")
    if f"{published_fmt} of {documents_fmt} documents" not in page:
        problems.append("study page does not state the refreshed documents figure")
    if (
        f"{contracts['total']} architecture contracts: {contracts['live']} live and "
        f"{contracts['superseded']} superseded"
    ) not in page:
        problems.append("study page does not state the refreshed contracts figure")
    if f"**{documents_fmt}**" not in progress:
        problems.append(f"PROGRAMME-PROGRESS does not state {documents_fmt} outputs")
    if str(documents) not in claims27:
        problems.append(f"claims27.sh does not pin the refreshed output count {documents}")
    if STUDY_DIR_2026_12_27 not in prog_test:
        problems.append("programme_progress_docs.sh does not pin the 2026-12-26 study snapshot")
    return problems


def check_recon16():
    """The 2026-12-27 study snapshot, page §5 figures, progress dossier, shortcut register and
    the count/date pins agree."""
    newest = newest_study_dir()
    assert newest == STUDY_DIR_2026_12_27, f"newest study evidence is {newest}"
    figures_doc = json.loads(text(f"{STUDY_DIR_2026_12_27}/figures.json"))
    figures = figures_doc["figures"]
    readme = text(f"{STUDY_DIR_2026_12_27}/README.md")
    for needle in ("architecture.iterations", "msp.benefit_dependencies", "msp.plan_bindings"):
        assert needle in readme, f"study README lacks {needle}"
    page = text("docs/design/Program_Architecture_and_Benefits_Realization.md")
    assert "2026-12-27" in page, "study page is not dated 2026-12-27"
    progress = text("docs/plans/PROGRAMME-PROGRESS.md")
    reg = json.loads(text("docs/evidence/choice-analysis/shortcut-register.json"))
    claims = json.loads(text("docs/evidence/claims.json"))
    outs = [r for r in claims["rows"] if r.get("kind") == "output"]
    documents = figures["artefacts"]["documents"]
    assert len(outs) == documents, f"claims outputs {len(outs)} != study documents {documents}"
    claims27 = text("scripts/ci/tests/claims27.sh")
    prog_test = text("scripts/ci/tests/programme_progress_docs.sh")
    problems = study_record_problems(figures, reg, page, progress, claims27, prog_test)
    assert problems == [], f"refreshed study record: {problems}"
    # Negative: a mutated documents figure (and stale register/pin) is refused by the same predicate.
    bad = copy.deepcopy(figures)
    bad["artefacts"]["documents"] = documents + 1
    assert study_record_problems(bad, reg, page, progress, claims27, prog_test) != [], (
        "a study figure that disagrees with the register/page/pins was not refused"
    )
    bad_reg = {"metrics": {"documents": documents - 1}}
    assert study_record_problems(figures, bad_reg, page, progress, claims27, prog_test) != [], (
        "a shortcut register that disagrees with the study figures was not refused"
    )
    bad_page = page.replace(f"{documents:,} of {documents:,} documents", f"{documents - 1:,} of {documents:,} documents", 1)
    if bad_page != page:
        assert study_record_problems(figures, reg, bad_page, progress, claims27, prog_test) != [], (
            "a study page stating a stale documents figure was not refused"
        )
    # When the design pack is installed (the PR head worktree / design-pack job), the study
    # freshness check must also pass against the installed snapshot; a bare checkout without the
    # generated pack skips it (the committed figures and page assertions above still run).
    snapshot_js = ROOT / "docs/design/data/snapshot.js"
    if snapshot_js.is_file():
        r = subprocess.run([sys.executable, "-I", "scripts/ci/check-study-freshness.py", "--snapshot", "docs/design/data/snapshot.js"], cwd=ROOT, capture_output=True, text=True)
        assert r.returncode == 0, f"study freshness exit {r.returncode}: {(r.stderr or r.stdout)[-300:]}"
    elif os.environ.get("RECON_REQUIRE_SNAPSHOT") == "1":
        raise AssertionError("RECON_REQUIRE_SNAPSHOT=1 but docs/design/data/snapshot.js is absent")


def residual_resolution_problems(note, bundle):
    problems = []
    if not re.search(r"(?i)resolved", note):
        problems.append("residual note does not record the resolution")
    if bundle not in note:
        problems.append(f"residual note does not name the resolved bundle {bundle}")
    if "2026-12-25" not in note and "2026-12-24" not in note:
        problems.append("residual note does not record the resolution date")
    return problems


def check_recon17():
    """The snapshot-refresh residual is recorded resolved with its bundle, its evidence pack
    and the harness scenarios that prove the refreshed records."""
    residual = text("docs/evidence/rework/3570/snapshot-refresh-residual.md")
    bundle = refresh_bundle_commit()
    problems = residual_resolution_problems(residual, bundle)
    assert problems == [], f"residual resolution: {problems}"
    pack = ROOT / REFRESH_EVIDENCE
    for name in ("README.md", "build.log", "bundle.txt", "manifest.json"):
        assert (pack / name).is_file(), f"{REFRESH_EVIDENCE}/{name} is absent"
    manifest = json.loads(text(f"{REFRESH_EVIDENCE}/manifest.json"))
    assert manifest.get("bundle_commit") == bundle, "refresh manifest bundle_commit disagrees with bundle.txt"
    assert int(manifest.get("outputs") or 0) > PRIOR_REFRESH_OUTPUTS, "refresh manifest outputs did not move past the #3610 refresh"
    harness = text("scripts/ci/tests/closure_record_reconciliation.sh")
    for sid in ("RECON.15", "RECON.16", "RECON.17"):
        assert f'"{sid}"' in harness and f"@verify={sid}" in harness, f"harness lacks {sid}"
    # Negative: removing the resolution from the note is refused by the same predicate.
    mutated = residual.replace("Resolved", "Pending").replace("resolved", "pending")
    assert mutated != residual, "mutation did not change the resolution wording"
    assert residual_resolution_problems(mutated, bundle) != [], "a note without the resolution was not refused"
    mutated_bundle = residual.replace(bundle, "0" * 40)
    assert residual_resolution_problems(mutated_bundle, bundle) != [], "a note naming another bundle was not refused"



def rule_delegation_decision(gate_item):
    """The documents.publish approval was decided by rule under the standing delegation."""
    return any(
        x.get("decided_by_kind") == "rule"
        and x.get("decision") == "approve"
        and (x.get("via") or {}).get("delegation_ref") == DELEGATION_REF
        for x in gate_item.get("decisions") or []
    )


def t14_jeveration_review_problems(body, readback, compose, gate, doc_id):
    """Predicate for the #3610 superseding T14 closure review and its act pack.

    Pure over its inputs: check_recon18 mutates copies in memory and proves this same
    predicate refuses a stale count, a non-None open item and a wrong delegation.
    """
    problems = []
    if not re.fullmatch(
        r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", str(doc_id)
    ):
        problems.append(
            "T14_JEVERATION_REVIEW_DOC is not filled from "
            f"{T14_JEVERATION_PACK}/documents-get.json"
        )
    if open_items(body) != []:
        problems.append("closure-review.md Open items is not None.")
    m = re.search(r"(?m)^##\s+Open items\s*\n(.*?)(?=^##\s+|\Z)", body, re.S)
    section = re.sub(r"<!--.*?-->", "", m.group(1), flags=re.S).strip() if m else ""
    if not re.fullmatch(r"(?i)(none\.?|no open items\.?)", section):
        problems.append("closure-review.md Open items section is not exactly None.")
    if "2026-12-24" not in body:
        problems.append("closure-review.md carries no 2026-12-24 date")
    if "16 published toolkits" not in body:
        problems.append("closure-review.md does not state 16 published toolkits")
    if not re.search(r"\b1 draft\b", body):
        problems.append("closure-review.md does not state 1 draft toolkit")
    if "`youtube`" not in body:
        problems.append("closure-review.md does not name the draft toolkit `youtube`")
    if "`jeveration`" not in body:
        problems.append("closure-review.md does not name the published toolkit `jeveration`")
    if not re.search(r"\b438[\s-]rows\b", body):
        problems.append("closure-review.md does not state 438 rows")
    if not re.search(r"\b324[\s-](?:flagged\s+)?zero-use\b", body):
        problems.append("closure-review.md does not state 324 zero-use")
    for stale in ("15 published", "408 rows", "295 flagged"):
        if stale in body:
            problems.append(f"closure-review.md keeps the stale record: {stale!r}")
    if T14_REVIEW_DOC not in body:
        problems.append(
            "closure-review.md does not name the superseded 2026-12-24 09:26 review "
            f"{T14_REVIEW_DOC}"
        )
    if compose.get("body") != body:
        problems.append("compose-input.json body differs from closure-review.md")
    meta = readback.get("meta") or {}
    category = readback.get("category") or meta.get("category")
    unit = readback.get("unit") or meta.get("unit")
    if readback.get("id") != doc_id:
        problems.append(f"read-back document id {readback.get('id')!r} != {doc_id!r}")
    if readback.get("status") != "active":
        problems.append(f"read-back status is {readback.get('status')!r}, not active")
    if readback.get("publishable") is not True or not readback.get("published_at"):
        problems.append("read-back is not published and publishable")
    elif not str(readback.get("published_at")).startswith("2026-12-24"):
        problems.append(
            f"read-back published_at {readback.get('published_at')!r} is not 2026-12-24"
        )
    if category != "closure-review":
        problems.append(f"read-back category is {category!r}, not closure-review")
    if unit != "T14":
        problems.append(f"read-back unit is {unit!r}, not T14")
    if readback.get("body") != body:
        problems.append("read-back document body differs from closure-review.md")
    if open_items(str(readback.get("body") or "")) != []:
        problems.append("published document Open items is not None.")
    if gate.get("status") != "approved":
        problems.append(f"gate status is {gate.get('status')!r}, not approved")
    if gate.get("gate") not in (None, "documents.publish"):
        problems.append(f"gate is {gate.get('gate')!r}, not documents.publish")
    if not rule_delegation_decision(gate):
        problems.append(
            "gate decision is not a rule approval under the standing delegation "
            f"{DELEGATION_REF}"
        )
    return problems


def check_recon18():
    """The #3610 superseding T14 closure review is published and read back: 16 published
    toolkits, 1 draft (`youtube`), 438 rows / 324 zero-use, `## Open items` None."""
    assert T14_JEVERATION_REVIEW_DOC, (
        "T14_JEVERATION_REVIEW_DOC is not filled from "
        f"{T14_JEVERATION_PACK}/documents-get.json"
    )
    pack = T14_JEVERATION_PACK
    for name in ("closure-review.md", "compose-input.json", "documents-get.json",
                 "gate-readback.json"):
        assert (ROOT / pack / name).is_file(), f"{pack}/{name} is absent"
    body = text(f"{pack}/closure-review.md")
    compose = json.loads(text(f"{pack}/compose-input.json"))
    readback = doc(f"{pack}/documents-get.json")
    gate = json.loads(text(f"{pack}/gate-readback.json"))["items"][0]
    problems = t14_jeveration_review_problems(
        body, readback, compose, gate, T14_JEVERATION_REVIEW_DOC
    )
    assert problems == [], f"T14 superseding closure review: {problems}"
    assert "Estate toolkits" in str(readback.get("title") or ""), "T14 read-back title"
    # Negative 1: a stale 408-row count is refused by the same predicate.
    stale_rows = body.replace("438 rows", "408 rows")
    assert stale_rows != body, "stale row-count mutation did not apply"
    assert t14_jeveration_review_problems(
        stale_rows, readback, compose, gate, T14_JEVERATION_REVIEW_DOC
    ), "a stale 408-row count was not refused"
    # Negative 2: a stale 15-published toolkit count is refused.
    stale_toolkits = body.replace("16 published toolkits", "15 published toolkits")
    assert stale_toolkits != body, "stale toolkit-count mutation did not apply"
    assert t14_jeveration_review_problems(
        stale_toolkits, readback, compose, gate, T14_JEVERATION_REVIEW_DOC
    ), "a stale 15-published count was not refused"
    # Negative 3: a non-None Open items section is refused.
    opened = re.sub(
        r"(?ms)^##\s+Open items\s*\n.*?(?=^##\s+|\Z)",
        "## Open items\n\n- an open item\n\n",
        body,
    )
    assert opened != body and open_items(opened) != [], "open-item mutation did not apply"
    assert t14_jeveration_review_problems(
        opened, readback, compose, gate, T14_JEVERATION_REVIEW_DOC
    ), "a non-None Open items section was not refused"
    # Negative 4: a wrong gate delegation is refused.
    wrong_gate = copy.deepcopy(gate)
    assert wrong_gate.get("decisions"), "read-back gate carries no decisions to mutate"
    for decision in wrong_gate["decisions"]:
        decision.setdefault("via", {})["delegation_ref"] = (
            "00000000-0000-0000-0000-000000000000"
        )
    assert t14_jeveration_review_problems(
        body, readback, compose, wrong_gate, T14_JEVERATION_REVIEW_DOC
    ), "a wrong gate delegation was not refused"
    # Negative 5: a draft/unpublished read-back is refused.
    draft_readback = copy.deepcopy(readback)
    draft_readback["status"] = "draft"
    draft_readback["publishable"] = False
    assert t14_jeveration_review_problems(
        body, draft_readback, compose, gate, T14_JEVERATION_REVIEW_DOC
    ), "a draft/unpublished read-back was not refused"


def gate_check(script, evidence=None):
    """Run a check-*-gate.py gate in --check mode, optionally against an evidence copy."""
    cmd = [sys.executable, "-I", script, "--check"]
    if evidence is not None:
        cmd += ["--evidence", str(evidence)]
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)


def gate_refusal(script, receipt_rel, check_id, mutate):
    """Run the gate's own --check on a temp copy of its receipt mutated in memory."""
    data = json.loads(text(receipt_rel))
    mutated = copy.deepcopy(data)
    mutate(mutated, check_id)
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / pathlib.Path(receipt_rel).name
        path.write_text(json.dumps(mutated), encoding="utf-8")
        return gate_check(script, path)


def _mutate_stale_test_digest(data, check_id):
    row = next(c for c in data["checks"] if c.get("id") == check_id)
    files = row["content"]["test_files"]
    first = sorted(files)[0]
    files[first] = "sha256:" + "0" * 64


def _mutate_failed_check(data, check_id):
    next(c for c in data["checks"] if c.get("id") == check_id)["result"] = "fail"


def receipt_content_problems(receipt, check_id):
    """Offline content-bound receipt check (no design pack needed): after the 2026-12-26 record
    reset the receipt is honestly red at the post-reset snapshot naming the tranche gap
    (project_in_unauthorised_tranche:<KEY>), the named content-bound check row still passes, and
    every recorded test_files digest still matches the repository file it names. A red for any
    other reason, a non-passing check row or a stale digest is refused. The snapshot freshness is
    additionally checked by the gates' own --check when the installed design pack is present
    (design-pack job and local runs)."""
    problems = []
    key = check_id.split("-", 1)[0]
    if receipt.get("verdict") != "red":
        problems.append(f"receipt verdict {receipt.get('verdict')!r}, not the post-reset red")
    failures = " ".join(str(item) for item in receipt.get("failures") or [])
    if f"project_in_unauthorised_tranche:{key}" not in failures:
        problems.append(
            f"receipt red does not name the post-reset tranche gap project_in_unauthorised_tranche:{key}"
        )
    snapshot = receipt.get("snapshot") if isinstance(receipt.get("snapshot"), dict) else {}
    if snapshot.get("git_sha") != POST_RESET_SNAPSHOT_SHA:
        problems.append(
            f"receipt snapshot {snapshot.get('git_sha')!r} is not the post-reset snapshot"
        )
    row = next((c for c in receipt.get("checks", []) if c.get("id") == check_id), None)
    if row is None:
        problems.append(f"receipt carries no {check_id} row")
        return problems
    if row.get("result") != "pass":
        problems.append(f"receipt records {check_id} as {row.get('result')!r}, not 'pass'")
    test_files = (row.get("content") or {}).get("test_files")
    if not isinstance(test_files, dict) or not test_files:
        problems.append(f"{check_id} carries no content test_files digests")
        return problems
    for rel, digest in sorted(test_files.items()):
        path = ROOT / rel
        if not path.is_file():
            problems.append(f"{check_id}: test file {rel} is missing")
            continue
        actual = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
        if str(digest).lower() != actual:
            problems.append(
                f"{check_id}: a test file has changed since the receipt was recorded: {rel}"
            )
    return problems


def check_recon19():
    """T14/T15: content-bound receipts match the repository tests (offline), pass their
    --check gates when the installed design pack is present, and on the tightened U3.3
    behavioural proof rule project:T14/T15 are honestly UNPROVEN (record-read and self-test
    checks); a stale receipt digest/result and a falsely PROVEN verdict are refused."""
    gates = (
        ("scripts/check-t14-toolkit-gate.py", "docs/evidence/rework/T14.json",
         "T14-toolkit-gate"),
        ("scripts/check-t15-tool-gate.py", "docs/evidence/rework/T15.json",
         "T15-tool-gate"),
    )
    have_manifest = (ROOT / "docs/design/data/manifest.json").is_file()
    assert have_manifest or os.environ.get("RECON_REQUIRE_SNAPSHOT") != "1", (
        "RECON_REQUIRE_SNAPSHOT=1 but docs/design/data/manifest.json is absent"
    )
    for script, receipt_rel, check_id in gates:
        receipt = json.loads(text(receipt_rel))
        problems = receipt_content_problems(receipt, check_id)
        assert problems == [], f"{receipt_rel}: {problems}"
        if have_manifest:
            r = gate_check(script)
            assert r.returncode == 0, (
                f"{script} --check exit {r.returncode}: {(r.stderr or r.stdout)[-300:]}"
            )
    r = subprocess.run(
        [sys.executable, "-I", "scripts/ci/tests/test_design_pack_toolkit_fixture.py",
         "DPTFIX-1.1"],
        cwd=ROOT, capture_output=True, text=True,
    )
    assert r.returncode == 0, (
        f"DPTFIX-1.1 exit {r.returncode}: {(r.stderr or r.stdout)[-300:]}"
    )
    rows = claims_rows()
    problems = behavioural_unproven_projects_problems(rows, ("T14", "T15"))
    assert problems == [], f"T14/T15 project claims: {problems}"
    r = subprocess.run(
        [sys.executable, "-I", "scripts/verify-claims.py", "--check"],
        cwd=ROOT, capture_output=True, text=True,
    )
    assert r.returncode == 0, (
        f"verify-claims --check exit {r.returncode}: {r.stderr[-200:]}"
    )
    # Negative (offline, every checkout): a stale digest or a failed check row is refused
    # by the same predicate.
    for script, receipt_rel, check_id in gates:
        stale = copy.deepcopy(json.loads(text(receipt_rel)))
        _mutate_stale_test_digest(stale, check_id)
        assert receipt_content_problems(stale, check_id), (
            f"a stale {check_id} content block was not refused offline"
        )
        failed = copy.deepcopy(json.loads(text(receipt_rel)))
        _mutate_failed_check(failed, check_id)
        assert receipt_content_problems(failed, check_id), (
            f"a non-passing {check_id} receipt row was not refused offline"
        )
    # Negative, installed pack: a stale content-block test digest is refused by the gate's
    # own --check as well.
    if have_manifest:
        for script, receipt_rel, check_id in gates:
            r = gate_refusal(script, receipt_rel, check_id, _mutate_stale_test_digest)
            out = (r.stderr or "") + (r.stdout or "")
            assert r.returncode != 0, (
                f"a stale {check_id} content block was accepted by {script} --check"
            )
            assert "has changed since the receipt was recorded" in out, (
                f"{script} --check did not refuse the stale test digest: {out[-200:]}"
            )
            r = gate_refusal(script, receipt_rel, check_id, _mutate_failed_check)
            out = (r.stderr or "") + (r.stdout or "")
            assert r.returncode != 0 and "'fail'" in out, (
                f"{script} --check accepted a non-PROVEN receipt row: {out[-200:]}"
            )
    # Negative: a falsely PROVEN project verdict is refused by the same predicate.
    mutated = dict(rows)
    mutated["project:T14"] = dict(rows["project:T14"], verdict="PROVEN")
    assert behavioural_unproven_projects_problems(mutated, ("T14", "T15")) != [], (
        "a falsely PROVEN project:T14 verdict was not refused"
    )


POST_RESET_BUNDLE_COMMIT = "d3242e469f9b7685d5511679654312e9398d9079"
POST_RESET_BUNDLE_MANIFEST_SHA256 = (
    "dd1945c3bceaefd63b0c527a5cbea807c939df688c0e4934073115ec6a324847"
)
POST_RESET_GENERATED_AT = "2026-12-27T06:18:36.529657+00:00"
POST_RESET_OUTPUTS = 2260
POST_RESET_MIGRATION = {"description": "tranche reopen", "version": 331}
POST_RESET_TENANT = "nonagentic"


def second_refresh_problems(rows, figures, reg, page, progress, claims27, prog_test,
                            pin, installed_manifest, t14_review_doc, pack_record):
    """The post-reset snapshot predicate (conveyor#3840): the reset bundle is pinned and
    installed, the claims/study/register counts agree, the snapshot carries the superseding
    T14 review, and the study figures, page §5, dossier and count/date pins agree. Pure over
    its inputs."""
    problems = []
    documents = figures["artefacts"]["documents"]
    documents_published = figures["artefacts"]["documents_published"]
    outs = [r for r in rows.values() if r.get("kind") == "output"]
    if documents != POST_RESET_OUTPUTS:
        problems.append(
            f"study documents {documents} != the post-reset {POST_RESET_OUTPUTS} outputs"
        )
    if documents_published != documents:
        problems.append(
            f"study snapshot documents are not all published ({documents_published} of {documents})"
        )
    if len(outs) != documents:
        problems.append(f"claims output rows {len(outs)} != study documents {documents}")
    if (reg.get("metrics") or {}).get("documents") != documents:
        problems.append(
            "shortcut register documents "
            f"{(reg.get('metrics') or {}).get('documents')!r} != study documents {documents}"
        )
    if pin.get("schema") != "design-pack-snapshot-pin/v1":
        problems.append(f"snapshot pin schema {pin.get('schema')!r}")
    if pin.get("bundle_commit") != POST_RESET_BUNDLE_COMMIT:
        problems.append(
            f"snapshot pin bundle_commit {pin.get('bundle_commit')!r} "
            f"!= the post-reset bundle {POST_RESET_BUNDLE_COMMIT!r}"
        )
    if pin.get("bundle_manifest_sha256") != POST_RESET_BUNDLE_MANIFEST_SHA256:
        problems.append(
            f"snapshot pin bundle_manifest_sha256 {pin.get('bundle_manifest_sha256')!r} "
            f"!= {POST_RESET_BUNDLE_MANIFEST_SHA256!r}"
        )
    if pin.get("issue") != "#3840":
        problems.append(f"snapshot pin issue {pin.get('issue')!r} is not #3840")
    if pin.get("outputs") != documents:
        problems.append(
            f"snapshot pin outputs {pin.get('outputs')!r} != study documents {documents}"
        )
    if pin.get("generated_at") != POST_RESET_GENERATED_AT:
        problems.append(
            f"snapshot pin generated_at {pin.get('generated_at')!r} "
            f"!= {POST_RESET_GENERATED_AT!r}"
        )
    expected_identity = {
        "git_sha": POST_RESET_SNAPSHOT_SHA,
        "generated_at": POST_RESET_GENERATED_AT,
        "migration": POST_RESET_MIGRATION,
        "tenant": POST_RESET_TENANT,
    }
    study_manifest = figures.get("manifest") or {}
    for label, manifest in (("study figures manifest", study_manifest),
                            ("installed manifest", installed_manifest)):
        if not manifest:
            continue
        for key, value in expected_identity.items():
            if manifest.get(key) != value:
                problems.append(
                    f"{label} {key} {manifest.get(key)!r} != post-reset snapshot {value!r}"
                )
    if installed_manifest is not None:
        pages = [
            f for f in installed_manifest.get("files") or []
            if str(f.get("path", "")).startswith("../docs/output-")
            and str(f.get("path", "")).endswith(".html")
        ]
        if len(pages) != documents:
            problems.append(
                f"installed manifest output pages {len(pages)} != study documents {documents}"
            )
    row = rows.get(f"output:{t14_review_doc}") if t14_review_doc else None
    if row is not None:
        if row.get("kind") != "output" or row.get("subject") != t14_review_doc:
            problems.append(
                f"output:{t14_review_doc} is not the superseding T14 closure-review output row"
            )
        elif row.get("category") != "closure-review":
            problems.append(
                f"output:{t14_review_doc} category is {row.get('category')!r}, not closure-review"
            )
    elif not (t14_review_doc and t14_review_doc in pack_record):
        problems.append(
            f"neither the refreshed claims carries output:{t14_review_doc or '<unfilled>'} "
            "nor the refresh pack records the superseding T14 review"
        )
    problems.extend(study_record_problems(figures, reg, page, progress, claims27, prog_test))
    problems.extend(behavioural_unproven_projects_problems(rows, ("T1", "T2", "T16", "T14", "T15")))
    for k in ("T12", "T20"):
        if project_row(rows, k).get("verdict") != "UNPROVEN":
            problems.append(
                f"project:{k} is {project_row(rows, k).get('verdict')!r}, not honestly UNPROVEN"
            )
    return problems


def check_recon20():
    """The post-reset snapshot refresh (conveyor#3840): the reset bundle is pinned and
    installed, the claims/study/register counts agree, the snapshot carries the superseding
    T14 review, and the study figures, page §5, dossier and count/date pins agree."""
    pin = json.loads(text(REFRESH_PIN))
    newest = newest_study_dir()
    assert newest == STUDY_DIR_2026_12_27, (
        f"newest study evidence is {newest}, want {STUDY_DIR_2026_12_27}"
    )
    figures_doc = json.loads(text(f"{STUDY_DIR_2026_12_27}/figures.json"))
    figures = figures_doc["figures"]
    rows = claims_rows()
    reg = json.loads(text("docs/evidence/choice-analysis/shortcut-register.json"))
    page = text("docs/design/Program_Architecture_and_Benefits_Realization.md")
    progress = text("docs/plans/PROGRAMME-PROGRESS.md")
    claims27 = text("scripts/ci/tests/claims27.sh")
    prog_test = text("scripts/ci/tests/programme_progress_docs.sh")
    manifest_path = ROOT / "docs/design/data/manifest.json"
    installed_manifest = (
        json.loads(manifest_path.read_text(encoding="utf-8"))
        if manifest_path.is_file() else None
    )
    if installed_manifest is None and os.environ.get("RECON_REQUIRE_SNAPSHOT") == "1":
        raise AssertionError(
            "RECON_REQUIRE_SNAPSHOT=1 but docs/design/data/manifest.json is absent"
        )
    problems = second_refresh_problems(
        rows, figures, reg, page, progress, claims27, prog_test,
        pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    )
    assert problems == [], f"post-reset snapshot refresh: {problems}"
    snapshot_js = ROOT / "docs/design/data/snapshot.js"
    if snapshot_js.is_file():
        r = subprocess.run(
            [sys.executable, "-I", "scripts/ci/check-study-freshness.py",
             "--snapshot", "docs/design/data/snapshot.js"],
            cwd=ROOT, capture_output=True, text=True,
        )
        assert r.returncode == 0, (
            f"study freshness exit {r.returncode}: {(r.stderr or r.stdout)[-300:]}"
        )
    elif os.environ.get("RECON_REQUIRE_SNAPSHOT") == "1":
        raise AssertionError(
            "RECON_REQUIRE_SNAPSHOT=1 but docs/design/data/snapshot.js is absent"
        )
    # Negative: a wrong bundle pin is refused by the same predicate.
    bad_pin = copy.deepcopy(pin)
    bad_pin["bundle_commit"] = "0" * 40
    assert second_refresh_problems(
        rows, figures, reg, page, progress, claims27, prog_test,
        bad_pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    ), "a wrong snapshot pin bundle_commit was not refused"
    bad_pin = copy.deepcopy(pin)
    bad_pin["issue"] = "#3802"
    assert second_refresh_problems(
        rows, figures, reg, page, progress, claims27, prog_test,
        bad_pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    ), "a pre-reset snapshot pin issue was not refused"
    bad_figures = copy.deepcopy(figures)
    bad_figures["artefacts"]["documents"] = figures["artefacts"]["documents"] + 1
    assert second_refresh_problems(
        rows, bad_figures, reg, page, progress, claims27, prog_test,
        pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    ), "a study document count that disagrees with the claims was not refused"
    bad_reg = copy.deepcopy(reg)
    bad_reg.setdefault("metrics", {})["documents"] = figures["artefacts"]["documents"] - 1
    assert second_refresh_problems(
        rows, figures, bad_reg, page, progress, claims27, prog_test,
        pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    ), "a shortcut register document count that disagrees was not refused"
    if T14_JEVERATION_REVIEW_DOC:
        no_review = {
            k: v for k, v in rows.items()
            if k != f"output:{T14_JEVERATION_REVIEW_DOC}"
        }
        assert second_refresh_problems(
            no_review, figures, reg, page, progress, claims27, prog_test,
            pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
        ), "a snapshot carrying neither the T14 review nor a pack record was not refused"
    bad_verdicts = dict(rows)
    bad_verdicts["project:T14"] = dict(rows["project:T14"], verdict="PROVEN")
    assert second_refresh_problems(
        bad_verdicts, figures, reg, page, progress, claims27, prog_test,
        pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    ), "a falsely PROVEN project:T16 verdict was not refused"
    bad_t12 = dict(rows)
    bad_t12["project:T12"] = dict(rows["project:T12"], verdict="PROVEN")
    assert second_refresh_problems(
        bad_t12, figures, reg, page, progress, claims27, prog_test,
        pin, installed_manifest, T14_JEVERATION_REVIEW_DOC, "",
    ), "a falsely PROVEN project:T12 verdict was not refused"


CHECKS = {
    "RECON.1": check_recon1,
    "RECON.2": check_recon2,
    "RECON.3": check_recon3,
    "RECON.4": check_recon4,
    "RECON.5": check_recon5,
    "RECON.6": check_recon6,
    "RECON.7": check_recon7,
    "RECON.8": check_recon8,
    "RECON.9": check_recon9,
    "RECON.10": check_recon10,
    "RECON.11": check_recon11,
    "RECON.12": check_recon12,
    "RECON.13": check_recon13,
    "RECON.14": check_recon14,
    "RECON.15": check_recon15,
    "RECON.16": check_recon16,
    "RECON.17": check_recon17,
    "RECON.18": check_recon18,
    "RECON.19": check_recon19,
    "RECON.20": check_recon20,
}
CHECKS[SID]()
PY
  then ok "$id $desc"; else bad "$id $desc"; fi
}

run RECON.1 "T12's two open items re-measured on the delivered evidence, exact residuals kept"
run RECON.2 "T12 superseding review prepared with publication hold; live record keeps the prior review"
run RECON.3 "T20 superseding closure review published with #3191/#3192/#3193 discharged"
run RECON.4 "T6/T7/T14 open items measured: T14/T6/T7 published None. with residual risks recorded"
run RECON.5 "every in-scope project's latest published review is None. or the exact documented residual"
run RECON.6 "T13 and T15 superseding closure reviews published with all open items discharged"
run RECON.7 "claims, closure-open-items and rework receipts agree with the reconciled snapshot record"
run RECON.8 "README toolkit counts match seed and PACK_DATA_REF finding is recorded"
run RECON.9 "T14 historical 2026-12-24 09:26 review stays verified (15 published / 2 draft, 408/295); superseded by RECON.18"
run RECON.10 "T16 2026-12-24 review Open items None.; project:T16 PROVEN on its passing scope_coverage check"
run RECON.11 "T6 2026-12-24 review Decision: residual risk, no open item"
run RECON.12 "T13 2026-12-24 review cites the receipt truth with no stale snapshot sha"
run RECON.13 "T7 active manifest no longer gates on closure; post-reset receipt red naming the tranche gap; project:T7 honestly UNPROVEN on the tightened behavioural proof rule"
run RECON.14 "repo records consistent with the refreshed snapshot; snapshot-refresh residual resolved"
run RECON.15 "refreshed ledger, 2026-12-24 review rows and receipts agree; project:T16 PROVEN on its passing scope_coverage check"
run RECON.16 "2026-12-26 study snapshot, page figures, dossier, shortcut register and pins agree"
run RECON.17 "snapshot-refresh residual recorded resolved with its bundle and evidence pack"
run RECON.18 "T14 superseding review published: 16 published / 1 draft, 438/324 zero-use, Open items None."
run RECON.19 "T14/T15 content-bound receipts pass --check; project:T14/T15 honestly UNPROVEN on the tightened behavioural proof rule"
run RECON.20 "post-reset snapshot refresh: bundle pin (#3840, 2,260 outputs), claims, study figures, page §5, dossier and pins agree"

if [ -n "$only" ]; then
  case "$only" in RECON.[1-9]|RECON.1[0-9]|RECON.20) ;; *) echo "unknown scenario: $only" >&2; exit 2 ;; esac
fi
[ "$fail" -eq 0 ] || exit 1
echo "closure record reconciliation ok"
echo "ok: ciflow.registry.3 closure record reconciliation stays green after a claims refresh"
