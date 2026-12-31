#!/usr/bin/env bash
# programme_record_reset.sh — 2026-12-25 remediation U2 reset runner harness (issue #3809).
#
#   bash scripts/ci/tests/programme_record_reset.sh RESET.1
#   bash scripts/ci/tests/programme_record_reset.sh RESET.2
#   bash scripts/ci/tests/programme_record_reset.sh RESET.3
#   bash scripts/ci/tests/programme_record_reset.sh RESET.4
#   bash scripts/ci/tests/programme_record_reset.sh RESET.5
#   bash scripts/ci/tests/programme_record_reset.sh RESET.6
#   bash scripts/ci/tests/programme_record_reset.sh RESET.7
#   bash scripts/ci/tests/programme_record_reset.sh all
#
# @verify=RESET.1 the dry run prints the U2 plan from the snapshot and writes nothing
# @verify=RESET.2 apply is refused with no write when tranches.reopen is not registered or a gate is missing
# @verify=RESET.3 approved gates reopen the tranches and closed projects and a rerun makes no write
# @verify=RESET.4 the weak-evidence WBS nodes return to open and the orphan phases cancel
# @verify=RESET.5 the membership swap is fixed and the probe rows are reported blocked without a write
# @verify=RESET.6 the runbook and dry-run evidence exist and match the measured snapshot
# @verify=RESET.7 request-gates opens the tranche and change gates without an action and is idempotent
#
# Offline: a fixture snapshot in a temp directory and a stub transport passed through
# PROGRAMME_RECORD_CMD. No network, no database, no clock, no cargo compile.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1
SCRIPT="$ROOT/scripts/programme-record-reset.py"
only="${1:-all}"
case "$only" in
  all|RESET.1|RESET.2|RESET.3|RESET.4|RESET.5|RESET.6|RESET.7) ;;
  *) echo "usage: bash scripts/ci/tests/programme_record_reset.sh [RESET.1|...|RESET.7|all]" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/programme-record-reset.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
SNAP="$TMP/snapshot"
STUB="$TMP/stub.py"
STATE="$TMP/state.json"
LOG="$TMP/calls.jsonl"
EVIDENCE_FILE="$TMP/evidence.txt"
DECISION="33333333-0000-4000-8000-000000000001"
printf 'u2 reset harness evidence\n' > "$EVIDENCE_FILE"
FAILURES=0
FAIL_NAMES=""

note_fail() { FAILURES=$((FAILURES + 1)); FAIL_NAMES="$FAIL_NAMES $1"; echo "FAIL: $1"; }
ok() { echo "ok: $1"; }

# ── fixture snapshot ──────────────────────────────────────────────────────────────────────
python3 -I - "$SNAP" <<'PY'
import json
import sys
from pathlib import Path

out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
PROGRAMME = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
STREAM = "22222222-0000-4000-8000-000000000001"
TRANCHE = lambda n: f"11111111-0000-4000-8000-{n:012d}"
DECISION = "33333333-0000-4000-8000-000000000001"


def pid(i):
    return f"aaaaaaaa-0000-4000-8000-{i:012d}"


def wid(i):
    return f"bbbbbbbb-0000-4000-8000-{i:012d}"


def bid(i):
    return f"cccccccc-0000-4000-8000-{i:012d}"


tranches = []
for n in range(18):
    state = "authorised" if n in (15, 17) else "closed"
    tranches.append(
        {
            "id": TRANCHE(n),
            "number": n,
            "name": f"Tranche {n}",
            "state": state,
            "programme_id": PROGRAMME,
        }
    )

# 16 reconstructed reviews (tranches 0–13, 2026-12-21) + tranche 14 (12-15) + tranche 16 (12-21)
reviews = []
rid = 0
for n, count in [(0, 1), (1, 1), (2, 2), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1),
                 (8, 1), (9, 1), (10, 1), (11, 1), (12, 1), (13, 2)]:
    for k in range(count):
        rid += 1
        reviews.append(
            {
                "id": f"44444444-0000-4000-8000-{rid:012d}",
                "tranche_id": TRANCHE(n),
                "decision": "close" if n == 13 and k == 1 else "continue",
                "reviewed_at": "2026-12-21T07:5%d:00Z" % (rid % 10),
                "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
            }
        )
rid += 1
reviews.append(
    {"id": f"44444444-0000-4000-8000-{rid:012d}", "tranche_id": TRANCHE(14),
     "decision": "continue", "reviewed_at": "2026-12-15T10:53:46Z",
     "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545"}
)
rid += 1
reviews.append(
    {"id": f"44444444-0000-4000-8000-{rid:012d}", "tranche_id": TRANCHE(16),
     "decision": "continue", "reviewed_at": "2026-12-21T20:42:25Z",
     "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545"}
)

# (key, status, tranche number or None, viability, project_type, non_programme, start_card)
projects = [
    ("A1", "closed", 13, None, "delivery", False, False),
    ("GEMBA-WALK", "closed", 0, "rework", "delivery", False, False),
    ("M1", "closed", 14, None, "delivery", False, False),
    ("S00", "closed", 0, "rework", "delivery", False, False),
    ("S01", "closed", 0, "rework", "delivery", False, False),
    ("T19F", "closed", 6, "rework", "delivery", False, False),
    ("T2", "closed", 2, "rework", "delivery", False, False),
    ("T4", "closed", 4, "rework", "delivery", False, False),
    ("T6", "closed", 11, "rework", "delivery", False, False),
    ("T8", "closed", 11, "rework", "delivery", False, False),
    ("T15", "active", 12, "rework", "delivery", False, False),
    ("PLATFORM", "active", 0, None, "delivery", False, False),
    ("T7", "active", 5, None, "delivery", False, False),
    ("T16", "active", 4, None, "delivery", False, False),
    ("P0", "active", 0, None, "delivery", False, False),
    ("BLOG-PROGRAMME", "draft", 15, None, "delivery", False, False),
    ("CODING-DRILL", "active", 14, None, "delivery", False, False),
    ("BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING", "active", None, None, "blog_article", False, False),
    ("OPENPLANNER-V2-DEMO-PACKAGE-ASSE", "active", None, None, "delivery", True, True),
    ("PROCESS-FLOW-PROBE-2026-12-24", "active", None, None, "delivery", True, True),
]
project_rows = []
hierarchy_projects = {}
for index, (key, status, tnum, viability, ptype, non_programme, start_card) in enumerate(projects):
    ident = pid(index + 1)
    meta = {}
    if tnum is not None:
        meta["tranche"] = tnum
    if viability is not None:
        meta["viability"] = viability
    if start_card:
        meta["start_card_id"] = f"card-{key}"
        meta["start_state"] = "started"
    if ptype == "blog_article":
        meta["blog"] = {"backlog_row": "B-023"}
    project_rows.append(
        {
            "id": ident,
            "key": key,
            "name": key,
            "status": status,
            "tranche_id": TRANCHE(tnum) if tnum is not None else None,
            "programme_id": None if non_programme else PROGRAMME,
            "project_type_code": ptype,
            "meta": meta,
        }
    )
    # the membership table carries the BLOG-PROGRAMME / CODING-DRILL swap
    membership_tranche = tnum
    if key == "BLOG-PROGRAMME":
        membership_tranche = 14
    elif key == "CODING-DRILL":
        membership_tranche = 15
    hierarchy_projects[ident] = {
        "id": ident,
        "key": key,
        "name": key,
        "status": status,
        "tranche_id": TRANCHE(membership_tranche) if tnum is not None else None,
        "tranche_number": membership_tranche,
        "programme_id": None if non_programme else PROGRAMME,
        "membership_disagreement": membership_tranche != tnum,
        "gaps": [],
    }
by_key = {p["key"]: p for p in project_rows}

wbs = []


def node(i, project_key, kind, status, title, evidence):
    return {
        "id": wid(i),
        "project_id": by_key[project_key]["id"] if project_key in by_key else project_key,
        "kind": kind,
        "status": status,
        "title": title,
        "evidence": evidence,
        "version": 1,
    }


# 4 PLATFORM accepted work packages with narrative evidence
for i, title in enumerate(["CI and runners available", "Registry and ingress available",
                           "Postgres primary, backups and restore", "Shared workflows and archetypes"], 1):
    wbs.append(node(i, "PLATFORM", "work_package", "accepted", title,
                    ["docs/plans/development-process-speed.md", "a narrative phrase with no path"]))
# 3 T7 accepted deliverables citing an ephemeral /tmp transcript (dict evidence)
for i, title in enumerate(["T7 deliverable one", "T7 deliverable two", "T7 deliverable three"], 5):
    wbs.append(node(i, "T7", "deliverable", "accepted", title,
                    [{"kind": "test", "path": "crates/actions/tests/ops.rs", "ref": "a test"},
                     {"kind": "document", "path": "/tmp/u5a-r9/evidence/T7-acceptance.md", "ref": "transcript"}]))
# 3 T16 accepted deliverables with /tmp evidence
for i, title in enumerate(["T16 deliverable one", "T16 deliverable two", "T16 deliverable three"], 8):
    wbs.append(node(i, "T16", "deliverable", "accepted", title,
                    [{"kind": "document", "path": "/tmp/u5a-v14/evidence/T16-acceptance.md", "ref": "transcript"}]))
# 1 P0 accepted deliverable with a bare UUID in its evidence
wbs.append(node(11, "P0", "deliverable", "accepted", "Programme definition and architecture capability",
                ["docs/evidence/rework/P0.json", "acceptance/programme/P0.toml",
                 "docs/evidence/rework/tranche-0/acts.md",
                 "01a1ff22-296c-77ce-a9bb-02f57bff8e1b"]))
# a well-evidenced accepted PLATFORM deliverable: NOT selected
wbs.append(node(12, "PLATFORM", "deliverable", "accepted", "The standing platform record",
                ["docs/evidence/rework/PLATFORM.json", "acceptance/programme/PLATFORM.toml"]))
# 9 orphan phase nodes under a project id unknown to the snapshot
for i in range(9):
    wbs.append(
        {
            "id": wid(20 + i),
            "project_id": "ffffffff-0000-4000-8000-000000000001",
            "kind": "phase",
            "status": "accepted" if i == 0 else "open",
            "title": "Phase preliminary" if i == 0 else "Phase %d" % i,
            "evidence": [],
            "version": 1,
        }
    )

baselines = [
    {"id": bid(i), "project_id": by_key[k]["id"], "kind": "scope", "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
     "taken_at": "2026-11-21T17:48:43Z", "created_at": "2026-11-21T17:48:43Z"}
    for i, k in enumerate(["PLATFORM", "T7", "T16", "P0"], 1)
]

cells = {}
for project in project_rows:
    ident = project["id"]
    if project["programme_id"] is None or project["tranche_id"] is None:
        continue
    entry = hierarchy_projects[ident]
    tranche = entry["tranche_id"]
    cells.setdefault(tranche, []).append({"id": ident, "key": project["key"], "name": project["key"]})
stream_matrix = {
    "programme_id": PROGRAMME,
    "streams": [{"id": STREAM, "code": "BLOG", "title": "Conveyor-native blog"}],
    "tranches": [{"id": TRANCHE(n), "number": n} for n in range(18)],
    "cells": [
        {"stream_id": STREAM, "tranche_id": TRANCHE(n), "projects": cells.get(TRANCHE(n), [])}
        for n in range(18)
    ],
    "unassigned": [],
}

msp = {
    "schema": "design-snapshot/v1",
    "generated_at": "2026-12-24T15:24:35.500425+00:00",
    "tranches": tranches,
    "tranche_reviews": reviews,
    "hierarchy": {"project_count": len(project_rows), "projects": hierarchy_projects},
    "wbs_nodes": wbs,
    "project_baselines": baselines,
    "stream_matrix": stream_matrix,
}
programme = {
    "schema": "programme-snapshot/v1",
    "generated_at": "2026-12-26T08:06:21.627925+00:00",
    "programme": {"id": PROGRAMME, "name": "conveyor buildout", "status": "active"},
    "projects": project_rows,
    "test_projects": [],
}
(out / "msp.json").write_text(json.dumps(msp, indent=1), encoding="utf-8")
(out / "programme.json").write_text(json.dumps(programme, indent=1), encoding="utf-8")
PY

# ── stub transport ───────────────────────────────────────────────────────────────────────
cat > "$STUB" <<'PY'
#!/usr/bin/env python3
"""Stub programme-record transport for the reset harness: a tiny in-file engine."""
import json
import os
import sys

argv = sys.argv[1:]
raw = sys.stdin.read() or "{}"
payload = json.loads(raw) if raw.strip() else {}
# programme-record.py wraps a payload that carries its own `input` key in the admin
# envelope; the CLI unwraps it before the action sees it (approvals.request carries an
# `input` field), so the stub unwraps the same shape here.
if isinstance(payload, dict) and set(payload.keys()) == {"input"} and isinstance(payload["input"], dict):
    payload = payload["input"]
name = argv[argv.index("--name") + 1] if "--name" in argv else ""
if_match = int(argv[argv.index("--if-match") + 1]) if "--if-match" in argv else None
approval_arg = argv[argv.index("--approval-id") + 1] if "--approval-id" in argv else None

log_path = os.environ["RESET_STUB_LOG"]
with open(log_path, "a", encoding="utf-8") as handle:
    handle.write(json.dumps({"name": name, "input": payload, "if_match": if_match,
                             "approval_id": approval_arg}) + "\n")

state_path = os.environ["RESET_STUB_STATE"]
snap = os.environ["RESET_STUB_SNAPSHOT"]
msp = json.load(open(os.path.join(snap, "msp.json"), encoding="utf-8"))
prog = json.load(open(os.path.join(snap, "programme.json"), encoding="utf-8"))
state = json.load(open(state_path, encoding="utf-8"))
registry = os.environ.get("RESET_STUB_REGISTRY", "with")
gates_mode = os.environ.get("RESET_STUB_GATES", "approved")
change_mode = os.environ.get("RESET_STUB_CHANGE_GATES", "approved")


def save():
    with open(state_path, "w", encoding="utf-8") as handle:
        json.dump(state, handle)


def refuse(message):
    sys.stderr.write(f"error: {name} refused (422): {message}\n")
    sys.exit(1)


def out(value):
    print(json.dumps(value))
    sys.exit(0)


def project_row(ident):
    return next((p for p in prog["projects"] if p["id"] == ident), None)


def tranche_rows():
    rows = []
    for t in msp["tranches"]:
        row = dict(t)
        row["state"] = state["tranches"][t["id"]]
        rows.append(row)
    return rows


if name == "actions.list":
    names = ["tranches.list", "tranches.review_list", "projects.get", "wbs.get", "wbs.list",
             "baselines.list", "approvals.list", "registers.get", "documents.get", "actions.list",
             "programmes.stream_matrix", "programmes.project_assign", "projects.reopen",
             "projects.programme_meta", "wbs.update", "approvals.request", "changes.request"]
    if registry == "with":
        names.append("tranches.reopen")
    out({"actions": [{"name": n} for n in sorted(names)]})

if name == "documents.get":
    decision = "33333333-0000-4000-8000-000000000001"
    if payload.get("id") == decision:
        out({"id": decision, "status": "active", "category": "decision",
             "published_at": "2026-12-25T00:00:00Z", "title": "Programme remediation decision — 2026-12-25"})
    refuse("no such document")

if name == "approvals.list":
    items = []
    for row in state["approvals"]:
        if row.get("gate") == "tranche.reopen" and gates_mode == "missing":
            continue
        if row.get("gate") == "change" and change_mode == "missing":
            continue
        if payload.get("status") and row.get("status") != payload["status"]:
            continue
        if payload.get("project_id") and row.get("project_id") != payload["project_id"]:
            continue
        items.append(row)
    out({"items": items, "next_cursor": None})

if name == "tranches.list":
    out({"items": tranche_rows()})

if name == "projects.get":
    ident = payload.get("id")
    row = project_row(ident)
    if row is None:
        refuse("no such project")
    row = dict(row)
    row["version"] = state["projects"][ident]["version"]
    row["status"] = state["projects"][ident]["status"]
    row["meta"] = dict(row.get("meta") or {})
    row["meta"]["viability"] = state["projects"][ident]["viability"]
    out({"project": row, "boards": []})

if name == "wbs.get":
    ident = payload.get("id")
    node = next((n for n in msp["wbs_nodes"] if n["id"] == ident), None)
    if node is None:
        refuse("no such WBS node")
    row = dict(node)
    row["status"] = state["wbs"][ident]["status"]
    row["version"] = state["wbs"][ident]["version"]
    out(row)

if name == "baselines.list":
    items = [b for b in msp["project_baselines"] if b["project_id"] == payload.get("project_id")]
    out({"items": items})

if name == "registers.get":
    row = state["changes"].get(payload.get("id"))
    if row is None:
        refuse("no such register row")
    out(row)

if name == "programmes.stream_matrix":
    cells = {}
    for ident, mem in state["membership"].items():
        cells.setdefault((mem["tranche_id"], mem["stream_id"]), []).append(
            {"id": ident, "key": (project_row(ident) or {}).get("key")}
        )
    out({
        "programme_id": payload.get("programme_id"),
        "cells": [
            {"tranche_id": tid, "stream_id": sid, "projects": rows}
            for (tid, sid), rows in sorted(cells.items())
        ],
        "streams": msp["stream_matrix"]["streams"],
        "tranches": msp["stream_matrix"]["tranches"],
        "unassigned": [],
    })

if name == "programmes.project_assign":
    ident = payload["project_id"]
    state["membership"][ident] = {"tranche_id": payload["tranche_id"],
                                  "stream_id": payload["stream_id"]}
    save()
    out({"project_id": ident,
         "stream": {"project_id": ident, "stream_id": payload["stream_id"]},
         "tranche": {"project_id": ident, "tranche_id": payload["tranche_id"],
                     "stream_id": payload["stream_id"]}})

if name == "tranches.reopen":
    ident = payload["tranche_id"]
    approval = payload.get("approval_id")
    approved = [
        row for row in state["approvals"]
        if row.get("id") == approval and row.get("gate") == "tranche.reopen"
        and row.get("status") == "approved" and str(row.get("target")) == ident
        and gates_mode != "missing"
    ]
    if not approved:
        refuse("approval_missing")
    if state["tranches"].get(ident) not in ("closed", "authorised"):
        refuse("tranche_not_reopenable")
    state["tranches"][ident] = payload.get("to_state") or "planned"
    save()
    out({"id": ident, "state": state["tranches"][ident]})

if name == "projects.programme_meta":
    ident = payload["id"]
    current = state["projects"][ident]
    if if_match is not None and if_match != current["version"]:
        refuse("stale version")
    for key, value in (payload.get("meta") or {}).items():
        if key == "viability":
            current["viability"] = value
    current["version"] += 1
    save()
    out({"project": {"id": ident, "meta": {"viability": current["viability"]}}})

if name == "projects.reopen":
    ident = payload["id"]
    current = state["projects"][ident]
    if current["status"] != "closed":
        refuse("only a closed project can be reopened")
    if current["viability"] != "rework":
        sys.stderr.write("error: projects.reopen refused (409): rework_verdict_missing\n")
        sys.exit(1)
    current["status"] = "active"
    current["version"] += 1
    save()
    out({"project": {"id": ident, "status": "active"}})

if name == "wbs.update":
    ident = payload["id"]
    current = state["wbs"][ident]
    if if_match is not None and if_match != current["version"]:
        refuse("stale version")
    current["status"] = payload.get("status") or current["status"]
    current["version"] += 1
    save()
    out({"id": ident, "status": current["status"], "version": current["version"]})

if name == "approvals.request":
    # The engine's approvals.request validation (crates/actions/src/control/approvals.rs):
    #   gate and kind non-empty;
    #   `action` present must equal `gate` (422 "a gate opened for an action must carry that
    #   action's name as its gate") and must declare an approval_target (422 "declares no
    #   approval target"), and naming an action requires its `input`;
    #   a parent (project_id/card_id/run_id) or a literal target is required.
    gate_name = str(payload.get("gate") or "").strip()
    kind_name = str(payload.get("kind") or "").strip()
    if not gate_name:
        refuse("a gate name is required")
    if not kind_name:
        refuse("a gate kind is required")
    if payload.get("action") is not None:
        if payload.get("action") != gate_name:
            refuse("a gate opened for an action must carry that action's name as its gate")
        if payload.get("action") != "documents.publish":
            refuse(f"{payload.get('action')} declares no approval target, so a gate cannot authorise it")
        if payload.get("input") is None:
            refuse("naming an action requires the input it will be invoked with")
    if not any(payload.get(key) for key in ("project_id", "card_id", "run_id", "target")):
        refuse(
            "an approval must belong to a project, a card or a run, or name a destructive "
            "action (with its input) whose computed target it authorises"
        )
    nxt = state["next"]
    state["next"] = nxt + 1
    row = {
        "id": f"abababab-0000-4000-8000-{nxt:012d}",
        "gate": payload.get("gate"),
        "kind": payload.get("kind"),
        "status": "pending",
        "target": payload.get("target"),
        "project_id": payload.get("project_id"),
        "description": payload.get("description", ""),
        "evidence": payload.get("evidence") or [],
        "decisions": [],
    }
    state["approvals"].append(row)
    save()
    out({"id": row["id"]})

if name == "changes.request":
    nxt = state["next"]
    state["next"] = nxt + 1
    change_id = f"dcdcdcdc-0000-4000-8000-{nxt:012d}"
    approval_id = f"efefefef-0000-4000-8000-{nxt:012d}"
    state["changes"][change_id] = {
        "id": change_id, "kind": "change", "baseline_ref": payload.get("baseline_id"),
        "project_id": payload.get("project_id"),
    }
    state["approvals"].append({
        "id": approval_id, "gate": "change", "kind": "pm", "status": "pending",
        "project_id": payload.get("project_id"), "target": None,
        "description": f"Approve change {change_id}",
        "evidence": [{"id": payload.get("baseline_id"), "kind": "baseline"}],
        "decisions": [],
    })
    save()
    out({"change_id": change_id, "approval_id": approval_id})

sys.stderr.write(f"error: stub has no handler for {name}\n")
sys.exit(1)
PY

# ── fixture state builder ────────────────────────────────────────────────────────────────
cat > "$TMP/make_state.py" <<'PY'
#!/usr/bin/env python3
import json
import sys
from pathlib import Path

snap = Path(sys.argv[1])
out = Path(sys.argv[2])
mode = sys.argv[3] if len(sys.argv) > 3 else "with-gates"
msp = json.loads((snap / "msp.json").read_text(encoding="utf-8"))
prog = json.loads((snap / "programme.json").read_text(encoding="utf-8"))
by_key = {p["key"]: p for p in prog["projects"]}

state = {
    "tranches": {t["id"]: t["state"] for t in msp["tranches"]},
    "projects": {
        p["id"]: {
            "status": p["status"],
            "viability": (p.get("meta") or {}).get("viability"),
            "version": 1,
        }
        for p in prog["projects"]
    },
    "wbs": {n["id"]: {"status": n["status"], "version": 1} for n in msp["wbs_nodes"]},
    "membership": {},
    "approvals": [],
    "changes": {},
    "next": 100,
}
# membership follows the stream matrix cells (the swapped state)
for cell in msp["stream_matrix"]["cells"]:
    for entry in cell["projects"]:
        state["membership"][entry["id"]] = {
            "tranche_id": cell["tranche_id"],
            "stream_id": cell["stream_id"],
        }

# 18 approved tranche.reopen gates (one per tranche), skipped for the no-gates fixture
gate_index = 0
for t in (msp["tranches"] if mode != "no-gates" else []):
    gate_index += 1
    state["approvals"].append({
        "id": f"eeeeeeee-0000-4000-8000-{gate_index:012d}",
        "gate": "tranche.reopen",
        "kind": "gate",
        "status": "approved",
        "target": t["id"],
        "project_id": None,
        "description": f"Request the tranche.reopen gate for tranche {t['number']}",
        "evidence": [],
        "decisions": [{"decision": "approve", "decided_by_kind": "human",
                       "approver_id": "01a1e8a7-8b23-76a9-9114-aafb95f7a545"}],
    })

# approved change gates for the four WBS projects that hold an approved scope baseline
for index, (baseline) in enumerate(msp["project_baselines"] if mode != "no-gates" else [], 1):
    change_id = f"dddddddd-0000-4000-8000-{index:012d}"
    approval_id = f"eeeeeeee-0000-4000-8000-{500 + index:012d}"
    state["changes"][change_id] = {
        "id": change_id,
        "kind": "change",
        "baseline_ref": baseline["id"],
        "project_id": baseline["project_id"],
    }
    state["approvals"].append({
        "id": approval_id,
        "gate": "change",
        "kind": "pm",
        "status": "approved",
        "project_id": baseline["project_id"],
        "target": None,
        "description": f"Approve change {change_id}",
        "evidence": [{"id": baseline["id"], "kind": "baseline"}],
        "decisions": [{"decision": "approve", "decided_by_kind": "human",
                       "approver_id": "01a1e8a7-8b23-76a9-9114-aafb95f7a545"}],
    })

out.write_text(json.dumps(state), encoding="utf-8")
PY

python3 -I "$TMP/make_state.py" "$SNAP" "$STATE" || { echo "FAIL: fixture state"; exit 1; }

run_reset() {
  # run_reset [extra env assignments...] -- [script args...]
  local extra=()
  while [ "$1" != "--" ]; do extra+=("$1"); shift; done
  shift
  if [ "${#extra[@]}" -gt 0 ]; then
    env "${extra[@]}" PROGRAMME_RECORD_CMD="python3 -I $STUB" \
      RESET_STUB_STATE="$STATE" RESET_STUB_LOG="$LOG" RESET_STUB_SNAPSHOT="$SNAP" \
      python3 -I "$SCRIPT" "$@"
  else
    env PROGRAMME_RECORD_CMD="python3 -I $STUB" \
      RESET_STUB_STATE="$STATE" RESET_STUB_LOG="$LOG" RESET_STUB_SNAPSHOT="$SNAP" \
      python3 -I "$SCRIPT" "$@"
  fi
}

reset_state() {
  python3 -I "$TMP/make_state.py" "$SNAP" "$STATE" "${1:-with-gates}" || exit 1
  : > "$LOG"
}

WRITE_ACTIONS='tranches.reopen projects.reopen projects.programme_meta wbs.update programmes.project_assign approvals.request changes.request documents.publish documents.compose projects.archive projects.close'
writes_in_log() {
  python3 -I - "$LOG" "$WRITE_ACTIONS" <<'PY'
import json, sys
log, writes = sys.argv[1], set(sys.argv[2].split())
names = []
for line in open(log, encoding="utf-8"):
    if not line.strip():
        continue
    n = json.loads(line)["name"]
    if n in writes:
        names.append(n)
print(" ".join(names))
PY
}

# ── RESET.1 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.1; then
  reset_state
  out="$(run_reset RESET_STUB_REGISTRY=without -- --snapshot "$SNAP" --dry-run --json "$TMP/plan1.json" 2>"$TMP/err1")"
  rc=$?
  problems=""
  [ $rc -ne 0 ] && problems="$problems exit=$rc:$(cat "$TMP/err1")"
  [ -n "$(writes_in_log)" ] && problems="$problems write-invoked:$(writes_in_log)"
  python3 -I - "$TMP/plan1.json" <<'PY' || problems="$problems plan-check-failed"
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
assert d["counts"] == {"tranches": 18, "projects_reopen": 10, "wbs_readjudicate": 11,
                       "wbs_orphan_cancel": 9, "membership_fix": 2, "probe_rows": 2,
                       "reviews_void": 16}, d["counts"]
assert [t["to_state"] for t in d["tranches"]] == ["planned"] * 18
assert all(t["number"] != 15 or t["state"] == "authorised" for t in d["tranches"])
assert [p["key"] for p in d["projects_reopen"]] == [
    "A1", "GEMBA-WALK", "M1", "S00", "S01", "T19F", "T2", "T4", "T6", "T8"]
reasons = [n["reason"] for n in d["wbs_readjudicate"]]
assert reasons.count("platform-narrative-evidence") == 4 and reasons.count("tmp-evidence") == 6 and reasons.count("p0-bare-uuid") == 1, reasons
assert sorted(m["key"] for m in d["membership_fix"]) == ["BLOG-PROGRAMME", "CODING-DRILL"]
for m in d["membership_fix"]:
    if m["key"] == "BLOG-PROGRAMME":
        assert m["to_tranche_number"] == 15 and m["from_tranche_number"] == 14
    if m["key"] == "CODING-DRILL":
        assert m["to_tranche_number"] == 14 and m["from_tranche_number"] == 15
assert sorted(p["key"] for p in d["probe_rows_blocked"]) == ["OPENPLANNER-V2-DEMO-PACKAGE-ASSE", "PROCESS-FLOW-PROBE-2026-12-24"]
assert len(d["reviews_void"]) == 16
assert d["preflight"]["registry"]["tranches.reopen"] is False
assert any("tranches.reopen" in note for note in d.get("blocked", [])), d.get("blocked")
PY
  if [ -n "$problems" ]; then note_fail "RESET.1:$problems"; else ok RESET.1; fi
fi

# ── RESET.2 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.2; then
  problems=""
  # (a) registry without tranches.reopen
  reset_state
  run_reset RESET_STUB_REGISTRY=without -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" >"$TMP/out2a" 2>&1
  rc=$?
  [ $rc -eq 0 ] && problems="$problems (a) exited 0"
  grep -q "tranches.reopen" "$TMP/out2a" || problems="$problems (a) did not name tranches.reopen"
  [ -n "$(writes_in_log)" ] && problems="$problems (a) wrote:$(writes_in_log)"
  # (b) registry with the action but no approved tranche.reopen gate
  reset_state
  run_reset RESET_STUB_GATES=missing -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" >"$TMP/out2b" 2>&1
  rc=$?
  [ $rc -eq 0 ] && problems="$problems (b) exited 0"
  grep -q "tranche.reopen" "$TMP/out2b" || problems="$problems (b) did not name the missing gate"
  [ -n "$(writes_in_log)" ] && problems="$problems (b) wrote:$(writes_in_log)"
  # (c) decision_ref that does not resolve to a published decision document
  reset_state
  run_reset -- --snapshot "$SNAP" --apply --decision-ref "99999999-0000-4000-8000-000000000001" --evidence "$EVIDENCE_FILE" >"$TMP/out2c" 2>&1
  rc=$?
  [ $rc -eq 0 ] && problems="$problems (c) exited 0"
  grep -qi "decision" "$TMP/out2c" || problems="$problems (c) did not name the decision"
  [ -n "$(writes_in_log)" ] && problems="$problems (c) wrote:$(writes_in_log)"
  if [ -n "$problems" ]; then note_fail "RESET.2:$problems"; else ok RESET.2; fi
fi

# ── RESET.3 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.3; then
  reset_state
  out="$(run_reset -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" --json "$TMP/apply3.json" 2>"$TMP/err3")"
  rc=$?
  problems=""
  [ $rc -ne 0 ] && problems="$problems exit=$rc:$(tail -c 500 "$TMP/err3")"
  python3 -I - "$LOG" "$STATE" "$DECISION" "$SNAP" <<'PY' || problems="$problems apply-log-check-failed"
import json, sys
log, state_path, decision, snap = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
prog = json.load(open(snap + "/programme.json", encoding="utf-8"))
by_key = {p["key"]: p for p in prog["projects"]}
calls = [json.loads(line) for line in open(log, encoding="utf-8") if line.strip()]
name = lambda c: c["name"]
reopens = [c for c in calls if name(c) == "tranches.reopen"]
assert len(reopens) == 18, len(reopens)
assert all(c["input"].get("decision_ref") == decision for c in reopens)
assert all(c["input"].get("to_state") == "planned" for c in reopens)
assert all(c["approval_id"] or c["input"].get("approval_id") for c in reopens), "an approval id is passed to the write"
meta = [c for c in calls if name(c) == "projects.programme_meta"]
assert len(meta) == 2, [c["input"] for c in meta]
assert all(c["input"]["meta"].get("viability") == "rework" for c in meta)
assert {c["input"]["id"] for c in meta} == {by_key["A1"]["id"], by_key["M1"]["id"]}, {
    c["input"]["id"] for c in meta}
proj_reopens = [c for c in calls if name(c) == "projects.reopen"]
assert len(proj_reopens) == 10, len(proj_reopens)
assert all(c["input"].get("decision_ref") == decision for c in proj_reopens)
assert all(c["input"]["id"] != by_key["T15"]["id"] for c in proj_reopens)
state = json.load(open(state_path, encoding="utf-8"))
assert set(state["tranches"].values()) == {"planned"}, set(state["tranches"].values())
tranche0 = [t for t in state["tranches"] if t.endswith("000000000000")]
assert tranche0 and state["tranches"][tranche0[0]] == "planned"
assert sum(1 for v in state["projects"].values() if v["status"] == "active") >= 10
PY
  # second run: idempotent, no write
  : > "$LOG"
  run_reset -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" >"$TMP/out3b" 2>&1
  rc2=$?
  [ $rc2 -ne 0 ] && problems="$problems rerun-exit=$rc2"
  [ -n "$(writes_in_log)" ] && problems="$problems rerun-wrote:$(writes_in_log)"
  if [ -n "$problems" ]; then note_fail "RESET.3:$problems"; else ok RESET.3; fi
fi

# ── RESET.4 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.4; then
  reset_state
  out="$(run_reset -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" --json "$TMP/apply4.json" 2>"$TMP/err4")"
  rc=$?
  problems=""
  [ $rc -ne 0 ] && problems="$problems exit=$rc:$(tail -c 500 "$TMP/err4")"
  python3 -I - "$LOG" "$STATE" <<'PY' || problems="$problems wbs-log-check-failed"
import json, sys
log, state_path = sys.argv[1], sys.argv[2]
calls = [json.loads(line) for line in open(log, encoding="utf-8") if line.strip()]
updates = [c for c in calls if c["name"] == "wbs.update"]
opened = [c for c in updates if c["input"].get("status") == "open"]
cancelled = [c for c in updates if c["input"].get("status") == "cancelled"]
assert len(opened) == 11, len(opened)
assert len(cancelled) == 9, len(cancelled)
# the four WBS projects each pass their approved change id
assert all(c["input"].get("change_id") for c in opened), [c["input"] for c in opened if not c["input"].get("change_id")]
assert len({c["input"]["change_id"] for c in opened}) == 4, len({c["input"]["change_id"] for c in opened})
state = json.load(open(state_path, encoding="utf-8"))
assert sum(1 for v in state["wbs"].values() if v["status"] == "open") >= 11
assert sum(1 for v in state["wbs"].values() if v["status"] == "cancelled") == 9
PY
  # negative: an approved change gate is required for a WBS project with a scope baseline
  reset_state
  run_reset RESET_STUB_CHANGE_GATES=missing -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" >"$TMP/out4b" 2>&1
  rc2=$?
  [ $rc2 -eq 0 ] && problems="$problems change-gate-missing exited 0"
  grep -q "change" "$TMP/out4b" || problems="$problems change-gate-missing did not name the change gate"
  [ -n "$(writes_in_log)" ] && problems="$problems change-gate-missing wrote:$(writes_in_log)"
  if [ -n "$problems" ]; then note_fail "RESET.4:$problems"; else ok RESET.4; fi
fi

# ── RESET.5 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.5; then
  reset_state
  out="$(run_reset -- --snapshot "$SNAP" --apply --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" --json "$TMP/apply5.json" 2>"$TMP/err5")"
  rc=$?
  problems=""
  [ $rc -ne 0 ] && problems="$problems exit=$rc:$(tail -c 500 "$TMP/err5")"
  python3 -I - "$LOG" "$STATE" "$TMP/apply5.json" "$SNAP" <<'PY' || problems="$problems membership-check-failed"
import json, sys
log, state_path, receipt_path, snap = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
msp = json.load(open(snap + "/msp.json", encoding="utf-8"))
prog = json.load(open(snap + "/programme.json", encoding="utf-8"))
by_key = {p["key"]: p for p in prog["projects"]}
tranche14 = [t["id"] for t in msp["tranches"] if t["number"] == 14][0]
tranche15 = [t["id"] for t in msp["tranches"] if t["number"] == 15][0]
stream = msp["stream_matrix"]["streams"][0]["id"]
calls = [json.loads(line) for line in open(log, encoding="utf-8") if line.strip()]
assigns = [c for c in calls if c["name"] == "programmes.project_assign"]
assert len(assigns) == 2, len(assigns)
by_id = {c["input"]["project_id"]: c["input"] for c in assigns}
assert by_id[by_key["BLOG-PROGRAMME"]["id"]]["tranche_id"] == tranche15
assert by_id[by_key["CODING-DRILL"]["id"]]["tranche_id"] == tranche14
assert all(c["stream_id"] == stream for c in by_id.values())
assert not any(c["name"] == "projects.archive" for c in calls), "no doomed archive write"
state = json.load(open(state_path, encoding="utf-8"))
assert state["membership"][by_key["BLOG-PROGRAMME"]["id"]]["tranche_id"] == tranche15
assert state["membership"][by_key["CODING-DRILL"]["id"]]["tranche_id"] == tranche14
receipt = json.load(open(receipt_path, encoding="utf-8"))
blocked = [a for a in receipt["acts"] if a["action"] == "projects.archive" and a["status"] == "blocked"]
assert len(blocked) == 2, blocked
assert all("closed" in a["detail"] for a in blocked)
PY
  if [ -n "$problems" ]; then note_fail "RESET.5:$problems"; else ok RESET.5; fi
fi

# ── RESET.6 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.6; then
  problems=""
  RUNBOOK="$ROOT/docs/plans/procedures/programme-record-reset.md"
  EVIDENCE_JSON="$ROOT/docs/evidence/programme-record-reset/2026-12-26-dry-run.json"
  [ -f "$RUNBOOK" ] || problems="$problems runbook-missing"
  [ -f "$EVIDENCE_JSON" ] || problems="$problems evidence-missing"
  if [ -f "$RUNBOOK" ]; then
    for needle in "--dry-run" "--apply" "--request-gates" "tranches.reopen" "verify-claims.py" "build-programme-progress.py" "closure-open-items.py" "decision" "freeze" "tranches.review"; do
      grep -qF -- "$needle" "$RUNBOOK" || problems="$problems runbook-lacks:$needle"
    done
  fi
  if [ -f "$EVIDENCE_JSON" ]; then
    python3 -I - "$EVIDENCE_JSON" <<'PY' || problems="$problems evidence-check-failed"
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
assert d["counts"] == {"tranches": 18, "projects_reopen": 10, "wbs_readjudicate": 11,
                       "wbs_orphan_cancel": 9, "membership_fix": 2, "probe_rows": 2,
                       "reviews_void": 16}, d["counts"]
assert d["source"]["msp_generated_at"]
assert d["preflight"]["registry"]["tranches.reopen"] is False
assert any("tranches.reopen" in note for note in d.get("blocked", []))
PY
  fi
  if [ -n "$problems" ]; then note_fail "RESET.6:$problems"; else ok RESET.6; fi
fi

# ── RESET.7 ──────────────────────────────────────────────────────────────────────────────
if wants RESET.7; then
  problems=""
  reset_state no-gates
  out="$(run_reset -- --snapshot "$SNAP" --request-gates --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" --json "$TMP/gates7.json" 2>"$TMP/err7")"
  rc=$?
  [ $rc -ne 0 ] && problems="$problems exit=$rc:$(tail -c 500 "$TMP/err7")"
  python3 -I - "$LOG" "$TMP/gates7.json" "$SNAP" <<'PY' || problems="$problems request-gates-check-failed"
import json, sys
log, receipt_path, snap = sys.argv[1], sys.argv[2], sys.argv[3]
msp = json.load(open(snap + "/msp.json", encoding="utf-8"))
tranche_ids = {t["id"] for t in msp["tranches"]}
baseline_by_project = {b["project_id"]: b["id"] for b in msp["project_baselines"]}
calls = [json.loads(line) for line in open(log, encoding="utf-8") if line.strip()]
req = [c for c in calls if c["name"] == "approvals.request"]
assert len(req) == 18, len(req)
targets = set()
for c in req:
    p = c["input"]
    assert p.get("gate") == "tranche.reopen", p
    assert p.get("kind") == "gate", p
    assert p.get("target") in tranche_ids, p
    assert p.get("description"), p
    # the approvals.request contract: no action/input, because tranches.reopen declares no
    # approval_target and the engine refuses action != gate and an action with no target
    assert "action" not in p and "input" not in p, p
    targets.add(p["target"])
assert targets == tranche_ids, (len(targets), len(tranche_ids))
changes = [c for c in calls if c["name"] == "changes.request"]
assert len(changes) == 4, len(changes)
for c in changes:
    p = c["input"]
    assert p.get("project_id") in baseline_by_project, p
    assert p.get("baseline_id") == baseline_by_project[p["project_id"]], p
assert not any(c["name"] in ("approvals.decide", "tranches.reopen") for c in calls), \
    [c["name"] for c in calls]
receipt = json.load(open(receipt_path, encoding="utf-8"))
assert len([r for r in receipt["requested"] if r.get("status") == "requested"]) == 22, receipt
PY
  # idempotent: the second run sees the pending gates and requests nothing
  : > "$LOG"
  run_reset -- --snapshot "$SNAP" --request-gates --decision-ref "$DECISION" --evidence "$EVIDENCE_FILE" >"$TMP/out7b" 2>&1
  rc2=$?
  [ $rc2 -ne 0 ] && problems="$problems rerun-exit=$rc2:$(tail -c 300 "$TMP/out7b")"
  python3 -I - "$LOG" <<'PY' || problems="$problems rerun-requested-again"
import json, sys
calls = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
assert not any(c["name"] in ("approvals.request", "changes.request") for c in calls), \
    [c["name"] for c in calls]
PY
  if [ -n "$problems" ]; then note_fail "RESET.7:$problems"; else ok RESET.7; fi
fi

echo
if [ "$FAILURES" -gt 0 ]; then
  echo "programme_record_reset: FAILED ($FAIL_NAMES)"
  exit 1
fi
echo "programme_record_reset: OK — plan, preflight, apply, re-adjudication, membership, docs and gate requests"
exit 0
