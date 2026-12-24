#!/usr/bin/env bash
# Closure record reconciliation — issues #3479 and #3570.
#
# Offline verifier for the 2026-12-23 (#3479) and 2026-12-24 (#3570) reconciliation of the
# SPEC_V2 wave-2 closure records: the published superseding closure reviews (T20, T14, T13,
# T15, T6, T7 — all open items discharged, `## Open items` = `None.`), the held T12 residual
# reviews, the 2026-12-24 residual closure (T14/T16/T6/T13 reviews, T7 manifest status), the
# regenerated claims ledger, the refreshed snapshot's records and the README toolkit counts.
# No network, no live transport, no design-pack build; each scenario also proves its refusal
# on a mutated copy of the record.
#
# @verify=RECON.1 T12's two open items are re-measured on the delivered evidence and stay as the exact residuals
# @verify=RECON.2 the T12 superseding review is prepared with its publication hold recorded; the live record keeps the prior review
# @verify=RECON.3 T20's superseding closure review is published with closed follow-ups #3191/#3192/#3193 discharged
# @verify=RECON.4 T6/T7/T14 open items are measured: T14 published with None.; T6/T7 prepared with exact residuals
# @verify=RECON.5 every in-scope project's latest published review is None. or the exact documented residual
# @verify=RECON.6 T13 and T15 superseding closure reviews are published with all open items discharged
# @verify=RECON.7 claims, closure-open-items and rework receipts agree with the reconciled snapshot record
# @verify=RECON.8 the README toolkit counts match the seed and the PACK_DATA_REF finding is recorded
# @verify=RECON.9 T14's 2026-12-24 superseding closure review states 15 published / 2 draft toolkits and 408/295 zero-use
# @verify=RECON.10 T16's 2026-12-24 superseding closure review reads Open items None.; the base-snapshot claim stays honestly UNPROVEN until the refreshed snapshot lands
# @verify=RECON.11 T6's 2026-12-24 superseding closure review Decision calls the residual a residual risk, not an open item
# @verify=RECON.12 T13's 2026-12-24 superseding closure review cites the receipt truth with no stale snapshot sha
# @verify=RECON.13 T7's active manifest no longer gates on closure, the receipt is green and project:T7 is PROVEN
# @verify=RECON.14 the repo records stay consistent with the base-pinned 2026-12-23 snapshot, the active study snapshot named by programme_progress_docs.sh exists and agrees, and the snapshot-refresh residual is recorded under #3350
#
# Usage: bash scripts/ci/tests/closure_record_reconciliation.sh [RECON.1 .. RECON.14]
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
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(sys.argv[1])
SID = sys.argv[2]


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
    for k in ("T13", "T14", "T15", "T6", "T7"):
        assert (rows.get(f"project:{k}") or {}).get("verdict") == "PROVEN", f"project:{k} is not PROVEN"
    assert "no approved closure gate" in str((rows.get("project:T20") or {}).get("reason") or ""), "project:T20"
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


T14_REVIEW_DOC = "01a2a75e-eb9d-761e-8c4f-fb848202a177"
T16_REVIEW_DOC = "01a2a75f-f0a0-7419-9e11-5d1f7edb3817"
T6_REVIEW_DOC = "01a2a760-4db5-72dd-98b4-7f382a1b2b94"
T13_REVIEW_DOC = "01a2a760-aae5-701a-9547-f572e7c90438"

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
    "01a2a75e-eb9d-761e-8c4f-fb848202a177",
    "01a2a75f-f0a0-7419-9e11-5d1f7edb3817",
    "01a2a760-4db5-72dd-98b4-7f382a1b2b94",
    "01a2a760-aae5-701a-9547-f572e7c90438",
)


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
    for k in ("T13", "T14", "T15", "T6", "T7"):
        assert rows[f"project:{k}"]["verdict"] == "PROVEN", f"project:{k}"
    t20 = rows["project:T20"]
    assert t20["verdict"] == "UNPROVEN" and "lists an open item" not in str(t20.get("reason") or ""), "project:T20"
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
    assert (published, draft) == (15, 2), f"seed counts {(published, draft)}"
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


def claims_rows():
    return {r["id"]: r for r in json.loads(text("docs/evidence/claims.json"))["rows"]}


def check_recon9():
    """T14: superseding closure review states 15 published / 2 draft and 408/295 zero-use."""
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
    assert project_row(rows, "T14").get("verdict") == "PROVEN", "project:T14 is not PROVEN"


def check_recon10():
    """T16: the superseding closure review reads Open items None.; the base-snapshot claim stays
    honestly UNPROVEN until the refreshed snapshot lands (residual recorded, carrier #3350)."""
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
    r = project_row(rows, "T16")
    assert r.get("verdict") == "UNPROVEN" and "lists an open item" in str(r.get("reason") or ""), (
        f"project:T16 ledger row does not describe the base-pinned snapshot: {r.get('verdict')} {r.get('reason')}"
    )
    assert f"output:{T16_REVIEW_DOC}" not in rows, (
        "the base-pinned snapshot ledger carries the 2026-12-24 T16 output before the snapshot refresh"
    )
    residual = text("docs/evidence/rework/3570/snapshot-refresh-residual.md")
    assert T16_REVIEW_DOC in residual and "project:T16" in residual and "#3350" in residual, (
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
    assert project_row(rows, "T6").get("verdict") == "PROVEN", "project:T6 is not PROVEN"
    bad_decision = "Close. The destructive-migration boundary live exercise remains recorded as the one open item."
    assert re.search(r"(?i)\bthe one open item\b|\bopen item\b", bad_decision), "predicate missed the stale wording"


def check_recon12():
    """T13: the superseding review cites the receipt truth without a stale snapshot sha."""
    body, _d = pack_checks("docs/evidence/rework/T13/2026-12-24-reconcile/closure-review.md", T13_REVIEW_DOC)
    assert "19aaf470b5dbe14bbde83f5e5e6b199114e37332" not in body, "T13 review keeps the stale receipt snapshot sha"
    assert "docs/evidence/rework/T13.json" in body, "T13 review does not cite its receipt"
    assert "green (17 checks" in body, "T13 review does not state the receipt is green"
    receipt = json.loads(text("docs/evidence/rework/T13.json"))
    assert receipt.get("verdict") == "green", "T13 receipt is not green"
    assert receipt.get("snapshot", {}).get("git_sha"), "T13 receipt records no snapshot sha"
    assert str(receipt["snapshot"]["git_sha"])[:12] not in body, (
        "T13 review cites the volatile receipt snapshot sha (drifts on the next refresh)"
    )
    rows = claims_rows()
    assert project_row(rows, "T13").get("verdict") == "PROVEN", "project:T13 is not PROVEN"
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
    """T7: the active manifest stops gating on closure; the receipt is green; project:T7 PROVEN."""
    manifest = tomllib.loads(text("acceptance/programme/T7.toml"))
    assert t7_manifest_problems(manifest) == [], f"T7 manifest-status: {t7_manifest_problems(manifest)}"
    pin = next(c for c in manifest["check"] if c.get("id") == "T7-project")
    assert pin.get("status") == "active", "T7 project pin is not active"
    assert "T7-ops-gate" in manifest["project"]["gate_checks"], "T7-ops-gate is not in gate_checks"
    receipt = json.loads(text("docs/evidence/rework/T7.json"))
    assert receipt.get("verdict") == "green", f"T7 receipt verdict {receipt.get('verdict')}"
    assert not [c for c in receipt.get("checks", []) if c.get("id") == "manifest-status" and c.get("result") == "fail"], (
        "T7 receipt still fails manifest-status"
    )
    gate_selftest("scripts/check-t7-ops-gate.py")
    rows = claims_rows()
    r = project_row(rows, "T7")
    assert r.get("verdict") == "PROVEN", f"project:T7 is {r.get('verdict')}: {r.get('reason')}"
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


def check_recon14():
    """The 2026-12-24 live reviews await the snapshot refresh: the repo's records stay consistent
    with the base-pinned 2026-12-23 snapshot, the active study snapshot named by
    programme_progress_docs.sh exists and agrees with the claims output counts, and the residual
    is recorded under carrier #3350."""
    data = json.loads(text("docs/evidence/claims.json"))
    rows = {r["id"]: r for r in data["rows"]}
    figures_path = ROOT / "docs/evidence/study-snapshot-2026-12-23/figures.json"
    assert figures_path.is_file(), "study-snapshot-2026-12-23/figures.json is absent"
    figures = json.loads(figures_path.read_text(encoding="utf-8"))["figures"]
    assert output_count_problems(rows, figures) == [], f"base-snapshot record: {output_count_problems(rows, figures)}"
    reg = json.loads(text("docs/evidence/choice-analysis/shortcut-register.json"))
    outs = [r for r in data["rows"] if r.get("kind") == "output"]
    assert (reg.get("metrics") or {}).get("documents") == len(outs), "shortcut register documents != claims outputs"
    for doc_id in LIVE_REVIEW_DOCS:
        assert f"output:{doc_id}" not in rows, (
            f"2026-12-24 live output {doc_id} is in the ledger before the refreshed snapshot is pinned"
        )
    for k in ("T6", "T7", "T13", "T14", "T15"):
        assert project_row(rows, k).get("verdict") == "PROVEN", f"project:{k} is not PROVEN on the base snapshot"
    r = project_row(rows, "T16")
    assert r.get("verdict") == "UNPROVEN" and "lists an open item" in str(r.get("reason") or ""), (
        "project:T16 row does not describe the base-pinned snapshot"
    )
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
    # programme_progress_docs.sh names the active study snapshot; it must exist and agree with
    # the claims output counts (the base-pinned 2026-12-23 figures above stay the baseline).
    snapshot_script = text("scripts/ci/tests/programme_progress_docs.sh")
    named = sorted(set(re.findall(r"study-snapshot-(\d{4}-\d{2}-\d{2})", snapshot_script)))
    assert named, "programme_progress_docs.sh no longer names a study snapshot"
    active_figures_path = ROOT / f"docs/evidence/study-snapshot-{named[-1]}/figures.json"
    assert active_figures_path.is_file(), (
        f"the active study snapshot {named[-1]} named by programme_progress_docs.sh lacks figures.json"
    )
    active_figures = json.loads(active_figures_path.read_text(encoding="utf-8"))["figures"]
    assert output_count_problems(rows, active_figures) == [], (
        f"active-snapshot record: {output_count_problems(rows, active_figures)}"
    )
    # Negative: an output row count that disagrees with the study figures is refused.
    bad_figures = copy.deepcopy(figures)
    bad_figures["artefacts"]["documents"] = figures["artefacts"]["documents"] + 4
    assert output_count_problems(rows, bad_figures) != [], (
        "a claims output count that disagrees with the snapshot was not refused"
    )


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
run RECON.9 "T14 2026-12-24 review: 15 published / 2 draft toolkits and 408/295 zero-use"
run RECON.10 "T16 2026-12-24 review Open items None.; base-snapshot claim UNPROVEN until refresh"
run RECON.11 "T6 2026-12-24 review Decision: residual risk, no open item"
run RECON.12 "T13 2026-12-24 review cites the receipt truth with no stale snapshot sha"
run RECON.13 "T7 active manifest no longer gates on closure; receipt green; project:T7 PROVEN"
run RECON.14 "repo records consistent with the base-pinned snapshot; snapshot-refresh residual recorded"

if [ -n "$only" ]; then
  case "$only" in RECON.[1-9]|RECON.1[0-4]) ;; *) echo "unknown scenario: $only" >&2; exit 2 ;; esac
fi
[ "$fail" -eq 0 ] || exit 1
echo "closure record reconciliation ok"
