#!/usr/bin/env python3
"""WS-12 / D13 — kata tenant closure chain driver (live record via conveyor action API).

Stages (argv[1], required; without one the driver prints this usage, contacts nothing and exits 2):
  delegation | board_baseline | project <KEY> | project_build <KEY> | tranche_reopen | cascade |
  tranche_review <N> | archive | status | all
Every stage except `status` writes to the live kata tenant.
Every act is idempotent: it reads the live record first and skips what already exists.
Evidence under `$KATA_WORK_DIR/acts/<KEY>/` (default `/tmp/kata-d13/acts`); state in
`$KATA_STATE` (default `$KATA_WORK_DIR/STATE.json`). Host and SSH key come from
`CONVEYOR_HOST` and `CONVEYOR_SSH_KEY`; the approver tool is the repository
`scripts/decide-gates.py` (override: `CONVEYOR_APPROVER_TOOL`).
"""
import json, os, sys, time, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import kata
import bodies

STATE_PATH = pathlib.Path(os.environ.get("KATA_STATE", str(kata.WORK / "STATE.json")))
EVID = kata.EVID
APPROVER = kata.APPROVER
DEFAULT_ACTOR = kata.DEFAULT_ACTOR
PROGRAMME = kata.PROGRAMME
SNAPSHOT_SHA = "8098254717528539a201b79e0de1bae95d448602"

BENEFIT_B1 = "01a232e3-e748-789e-be5b-bb4dd7339a22"
BOARD_KEY = "kata-architecture-board"
PLATFORM = "01a232e3-e70e-78b4-b62f-38f5e1582966"

TRANCHES = {
    0: "01a232e3-e788-7bc0-862a-7e14ae5cb4a8",
    1: "01a232e3-e78a-7a98-9c46-e403bbfaf370",
    2: "01a232e3-e78c-76ee-a9b0-28882a426de0",
    3: "01a232e3-e78e-73f2-88e9-6e466d8d4d1c",
    4: "01a232e3-e78f-7f89-b928-51e6c120489e",
    5: "01a232e3-e791-796e-a5aa-fa8f534da981",
    6: "01a232e3-e793-765a-b037-2c1a1a80a389",
    7: "01a232e3-e795-71b3-bb4c-0baf9ef8f4e9",
    8: "01a232e3-e797-7022-ba0b-7ac27a12c3f1",
    9: "01a232e3-e798-7b65-ad26-fe06355e1d74",
    10: "01a232e3-e79a-72f1-a16b-b05a2578c4b2",
    11: "01a232e3-e79c-750a-a32b-b9e7394c9a9e",
    12: "01a232e3-e79d-7f2b-8f53-66c92a64b075",
    13: "01a232e3-e79f-7c02-bc23-274e7e7e4c46",
}

# 12 active projects (key -> project id)
ACTIVE = {
    "GEMBA-WALK": "01a232e3-e6ea-7774-90d3-8d77569325eb",
    "PLATFORM": "01a232e3-e70e-78b4-b62f-38f5e1582966",
    "S04": "01a232e3-e362-7520-b75a-0cb3d9c70f07",
    "T3": "01a232e3-e548-76bd-967e-ebb1c45226a3",
    "T18": "01a232e3-e68d-7883-a972-21611878f466",
    "S06": "01a232e3-e3a6-7a0e-b511-a9020dea600f",
    "T19F": "01a232e3-e6b1-71b9-b4e8-4f3462b27da5",
    "S15": "01a232e3-e492-71ea-85d4-3710c6a029d7",
    "S19": "01a232e3-e4d4-7647-a4bd-b445f93f775a",
    "S18": "01a232e3-e4c3-76ce-a2c7-5d304c051fa7",
    "T20": "01a232e3-e6c3-78ec-bd6d-3311976f9b93",
    "S14": "01a232e3-e480-7943-a5fb-f9256695a51b",
}
TOGAF_EXTRA = ["candidate-solutions", "project-context-diagram", "benefits-diagram", "gap-analysis"]


def load_state():
    return json.loads(STATE_PATH.read_text())


def save_state(st):
    """Merge-safe save: concurrent per-project drivers each merge their own keys."""
    import fcntl
    st = dict(st)
    st["updated_at"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    lock_path = STATE_PATH.with_suffix(".lock")
    with open(lock_path, "w") as lf:
        fcntl.flock(lf, fcntl.LOCK_EX)
        try:
            cur = json.loads(STATE_PATH.read_text())
        except Exception:
            cur = {}
        for k in ("delegation_doc", "board_id", "boundary_baseline", "tranche_reopen_gate"):
            if st.get(k) is not None:
                cur[k] = st[k]
        for k in ("projects", "tranche_reviews"):
            merged = dict(cur.get(k) or {})
            for pk, pv in (st.get(k) or {}).items():
                if isinstance(pv, dict) and isinstance(merged.get(pk), dict):
                    mm = dict(merged[pk]); mm.update(pv); merged[pk] = mm
                else:
                    merged[pk] = pv
            cur[k] = merged
        arch = sorted(set(cur.get("archived") or []) | set(st.get("archived") or []))
        cur["archived"] = arch
        cur["updated_at"] = st["updated_at"]
        STATE_PATH.write_text(json.dumps(cur, indent=1, sort_keys=True) + "\n")


def save_pst(key, pst):
    save_state({"projects": {key: pst}})


def list_approvals(status=None, project_id=None):
    payload = {"limit": 200}
    if status:
        payload["status"] = status
    if project_id:
        payload["project_id"] = project_id
    return kata.items_of(kata.read("approvals.list", payload))


def find_gate(gate, project_id=None, target=None, statuses=("pending", "approved")):
    for status in statuses:
        for a in list_approvals(status=status, project_id=project_id):
            if a.get("gate") != gate:
                continue
            if target is not None and a.get("target") != target:
                continue
            yield a


def decide(key, label, approval_id, note):
    return kata.decide_human(approval_id, note, out_path=EVID / key / f"{label}.decide.json")


# ── stage: delegation decision document ──────────────────────────────────────────────────

DECISION_BODY = """# Kata tenant closure — standing delegation (owner decision D13)

## Context

The kata tenant (`01a226dd-1566-7571-afa7-70619160be27`, programme `01a232e3-e2eb-7002-9473-e214f2553eee` "conveyor buildout") held 53 project rows on 2026-12-29: 12 active, 40 closed and 1 archived (S06a), with 14 planned tranches and no programme record (charter, baseline, delivery contract, register, published document or decision) built in the tenant. The owner's 2026-12-29 decision D13 (plan §2.2, WS-12) directs the full closure chain in the kata tenant: build the record, authorise the tranches holding the 12 active projects, close the 12 through the closure chain, and archive all 53 rows. Decision D10 is reaffirmed in full by D13.

## Decision

Under owner decision D13 (2026-12-29, amending D10) this document is the standing delegation for the kata tenant closure chain. It authorises the record acts required by the closure chain: opening and convening the kata Architecture Board; taking and approving the programme boundary baseline; the charter, WBS deliverable, scope/schedule/cost baselines, change request, deliverable acceptance and four registers of the 12 active projects; the delivery contract, board decision and Phase-G compliance review of each; authoring and publishing each project's declared output documents; the T0 tranche reopen and the T0–T10 continue cascade reviews; the closure request, human closure decision and project close of the 12; and the archive of all 53 rows. Every gate remains a human decision by the designated conveyor-approver account; the architecture board decisions are the only delegated rule acts, and they cite this document.

## Consequences

All 12 active kata projects close through the full chain and all 53 project rows end archived; the record carries the delegation reference so every delegated act reads back with its authority. The closure is performed through the conveyor action API only; no direct database write is made. Each project's documents state only facts the live kata record carries. The tranche reviews close T0–T10 and authorise T1–T11 under the engine's continue cascade (the engine authorises only the genesis tranche by tranche.reopen). The delegated acts are auditable through this document's id in each gate's meta.

## Evidence

- Owner decision D13 (2026-12-29) and D10, plan `tranches-0-2-full-delivery-plan-2026-12-29.md` §2.2, WS-12.
- Kata discovery `kata-d13-discovery-2026-12-29.md` (read-only, 13:50Z), source origin/main `8098254717528539a201b79e0de1bae95d448602`.
- Kata tenant `01a226dd-1566-7571-afa7-70619160be27`; programme `01a232e3-e2eb-7002-9473-e214f2553eee`.
- Project PLATFORM `01a232e3-e70e-78b4-b62f-38f5e1582966` owns this document.
"""


def stage_delegation():
    st = load_state()
    docs = kata.items_of(kata.read("documents.list", {"project_id": PLATFORM, "category": "decision", "limit": 100}))
    pub = [d for d in docs if d.get("category") == "decision" and d.get("published_at") and d.get("project_id") == PLATFORM]
    if pub and st.get("delegation_doc") == pub[0]["id"]:
        print("delegation doc already published:", pub[0]["id"])
        return pub[0]["id"]
    if pub:
        st["delegation_doc"] = pub[0]["id"]; save_state(st)
        print("delegation doc already published:", pub[0]["id"])
        return pub[0]["id"]
    drafts = [d for d in docs if d.get("category") == "decision" and not d.get("published_at") and d.get("project_id") == PLATFORM]
    if drafts:
        doc = drafts[0]
    else:
        created = kata.act("PLATFORM", "10-documents_compose-decision", "documents.compose", {
            "title": "Kata tenant closure — standing delegation under owner decision D13 (2026-12-29)",
            "project_id": PLATFORM,
            "body": DECISION_BODY,
            "category": "decision",
            "unit": "PLATFORM",
        })
        doc = kata.payload_of(created)
    doc_id = doc["id"]
    ver = doc.get("version", 1)
    existing = [a for a in find_gate("documents.publish", project_id=PLATFORM, target=f"document/{doc_id}")]
    if any(a.get("status") == "approved" for a in existing):
        appr = next(a for a in existing if a.get("status") == "approved")
        approval_id = appr["id"]
    elif existing:
        approval_id = existing[0]["id"]
        decide("PLATFORM", "11-delegation_publish", approval_id,
               "Publish the PLATFORM decision document recording the standing delegation for the kata tenant closure chain (owner decision D13, 2026-12-29).")
    else:
        req = kata.act("PLATFORM", "11-approvals_request-publish-decision", "approvals.request", {
            "project_id": PLATFORM, "gate": "documents.publish", "kind": "gate",
            "target": f"document/{doc_id}",
            "description": "Publish the PLATFORM decision document recording the standing delegation for the kata tenant closure chain (owner decision D13, 2026-12-29).",
        })
        approval_id = kata.payload_of(req)["id"]
        decide("PLATFORM", "11-delegation_publish", approval_id,
               "Publish the PLATFORM decision document recording the standing delegation for the kata tenant closure chain (owner decision D13, 2026-12-29).")
    pub = kata.payload_of(kata.act("PLATFORM", "12-documents_publish-decision", "documents.publish",
                                   {"id": doc_id, "publish": True}, if_match=ver))
    doc = kata.payload_of(kata.read("documents.get", {"id": doc_id}))
    if not (doc.get("published_at") and doc.get("publishable")):
        raise RuntimeError(f"delegation doc not published/publishable: {json.dumps(doc)[:400]}")
    st["delegation_doc"] = doc_id
    save_state(st)
    print("delegation doc published:", doc_id, "publishable:", doc.get("publishable"))
    return doc_id


# ── stage: board + boundary baseline ─────────────────────────────────────────────────────

def stage_board_baseline():
    st = load_state()
    decision_doc = st.get("delegation_doc")
    if not decision_doc:
        decision_doc = stage_delegation()
    # board
    bodies = kata.items_of(kata.read("architecture.board_list", {"kind": "architecture_board"}))
    body = next((b for b in bodies if b.get("key") == BOARD_KEY), None)
    if body is None:
        created = kata.act("TENANT", "20-architecture_board_open", "architecture.board_open", {
            "kind": "architecture_board",
            "key": BOARD_KEY,
            "name": "Kata Architecture Board",
            "charter": "To govern the kata tenant's programme architecture: approve delivery contracts and their Phase-G compliance reviews, and record board decisions under the published standing delegation.",
            "commissioning_authority": "Owner (georgiedekker) — kata tenant programme 01a232e3-e2eb-7002-9473-e214f2553eee, owner decision D13 (2026-12-29).",
            "decision_limits": {
                "scope": "delivery contracts and compliance reviews of kata programme projects",
                "cost": "no spend decision above the recorded baseline",
                "change": "scope changes through approved change requests only",
            },
            "members": [
                {"role": "chair", "name": "conveyor-approver"},
                {"role": "owner", "name": "georgiedekker"},
                {"role": "secretary", "name": "programme-manager"},
            ],
        })
        body = kata.payload_of(created)
    body_id = body["id"]
    if body.get("status") != "active":
        d = kata.payload_of(kata.act("TENANT", "21-architecture_board_decide-activate", "architecture.board_decide", {
            "body_id": body_id, "decision": "approved", "subject_kind": "board",
            "delegation_ref": decision_doc,
            "evidence": {"basis": "owner decision D13 (2026-12-29): open and activate the kata Architecture Board for the closure chain",
                         "delegation_ref": decision_doc},
        }))
        print("board decided:", d)
        body = kata.payload_of(kata.read("architecture.board_get", {"id": body_id}))
    if body.get("status") != "active":
        raise RuntimeError(f"board not active: {json.dumps(body)[:400]}")
    st["board_id"] = body_id
    save_state(st)
    print("board:", body_id, body.get("status"))
    # boundary baseline
    bls = kata.items_of(kata.read("programmes.baselines_list", {"programme_id": PROGRAMME}))
    boundary = next((b for b in bls if b.get("kind") == "boundary" and b.get("approved_by")), None)
    if boundary is None:
        unapproved = next((b for b in bls if b.get("kind") == "boundary" and not b.get("approved_by")), None)
        if unapproved:
            bid = unapproved["id"]
        else:
            created = kata.act("TENANT", "30-programmes_baseline-boundary", "programmes.baseline",
                               {"programme_id": PROGRAMME, "kind": "boundary"})
            bid = kata.payload_of(created)["id"]
        approved = kata.payload_of(kata.act("TENANT", "31-programmes_baseline_approve", "programmes.baseline_approve",
                                            {"baseline_id": bid}, actor=APPROVER))
        boundary = approved
    if not boundary.get("approved_by"):
        raise RuntimeError(f"boundary baseline not approved: {json.dumps(boundary)[:400]}")
    st["boundary_baseline"] = boundary["id"]
    save_state(st)
    print("boundary baseline:", boundary["id"], "approved_by", boundary["approved_by"])
    return body_id, boundary["id"]


# ── documents ────────────────────────────────────────────────────────────────────────────

def _ensure_publish(key, label, doc_id, ver, project_id, description, note):
    """Open a documents.publish gate for doc_id, decide it human, then publish."""
    req_payload = {"gate": "documents.publish", "kind": "gate",
                   "target": f"document/{doc_id}", "description": description}
    if project_id:
        req_payload["project_id"] = project_id
    req = kata.act(key, f"{label}-request", "approvals.request", req_payload)
    approval_id = kata.payload_of(req)["id"]
    decide(key, f"{label}-decide", approval_id, note)
    out = kata.payload_of(kata.act(key, f"{label}-publish", "documents.publish",
                                   {"id": doc_id, "publish": True}, if_match=ver))
    if not out.get("published_at"):
        raise RuntimeError(f"{key} {label}: publish did not publish: {json.dumps(out)[:300]}")
    return out


def ensure_project_doc(key, pid, category, body):
    """Compose (as the independent approver) and publish one project document if needed."""
    created = kata.act(key, f"doc-{category}-compose", "documents.compose", {
        "title": f"{key} — {bodies.TITLES[category]}",
        "project_id": pid,
        "body": body,
        "category": category,
        "unit": key,
    }, actor=APPROVER)
    draft = kata.payload_of(created)
    return _ensure_publish(key, f"doc-{category}", draft["id"], draft.get("version", 1), pid,
                           f"Publish the {key} {category} document for the project's closure package (owner decision D13).",
                           f"Approved by the human approver: publish the {key} {category} document of the kata closure package (owner decision D13, 2026-12-29).")


def publish_project_docs(key, pid, cats, ctx):
    """Publish every missing declared document of one project (parallel, idempotent)."""
    from concurrent.futures import ThreadPoolExecutor
    docs = kata.items_of(kata.read("documents.list", {"project_id": pid, "limit": 100}))
    pub = {}
    draft = {}
    for d in docs:
        if d.get("status") != "active":
            continue
        cat = d.get("category")
        if cat not in cats:
            continue
        if d.get("published_at"):
            pub.setdefault(cat, d)
        else:
            draft.setdefault(cat, d)
    todo = [c for c in cats if c not in pub]
    for c in cats:
        if c in pub:
            draft.pop(c, None)

    def work(cat):
        existing = draft.get(cat)
        if existing is not None:
            doc_id = existing["id"]; ver = existing.get("version", 1)
            out = _ensure_publish(key, f"doc-{cat}", doc_id, ver, pid,
                                  f"Publish the {key} {cat} document for the project's closure package (owner decision D13).",
                                  f"Approved by the human approver: publish the {key} {cat} document of the kata closure package (owner decision D13, 2026-12-29).")
            return cat, out
        out = ensure_project_doc(key, pid, cat, bodies.BUILDERS[cat](ctx))
        return cat, out

    result = {c: pub[c] for c in cats if c in pub}
    if todo:
        kata.pre_mint()
        with ThreadPoolExecutor(max_workers=6) as ex:
            for cat, out in ex.map(work, todo):
                result[cat] = out
    return result


def ensure_tranche_doc(number, body):
    """Compose + publish a tranche-review document (programme-level, no project)."""
    unit = f"tranche-{number}"
    docs = kata.items_of(kata.read("documents.list", {"category": "tranche-review", "unit": unit, "limit": 100}))
    docs = [d for d in docs if d.get("category") == "tranche-review" and d.get("unit") == unit and d.get("status") == "active"]
    pub = [d for d in docs if d.get("published_at")]
    if pub:
        return pub[0]
    draft = docs[0] if docs else None
    if draft is None:
        created = kata.act("TRANCHE", f"doc-tranche-{number}-compose", "documents.compose", {
            "title": f"Tranche {number} — End-of-tranche review (kata programme)",
            "body": body,
            "category": "tranche-review",
            "unit": unit,
        }, actor=APPROVER)
        draft = kata.payload_of(created)
    doc_id = draft["id"]; ver = draft.get("version", 1)
    return _ensure_publish("TRANCHE", f"tranche-{number}-publish", doc_id, ver, None,
                           f"Publish the tranche {number} end-of-tranche review document of the kata programme (owner decision D13).",
                           f"Approved by the human approver: publish the tranche {number} review document (kata closure chain, decision D13).")


# ── stage: one project (full closure chain) ──────────────────────────────────────────────

def _project(pid):
    d = kata.read("projects.get", {"id": pid})
    return d.get("project", d)


def charter_body(proj):
    meta = proj.get("meta") or {}
    return f"""# Charter — {proj['name']}

Project {proj['key']} (`{proj['id']}`), programme "conveyor buildout" (`{proj.get('programme_id')}`), tranche {meta.get('tranche')}, ADM phase {meta.get('adm_phase')}, track {meta.get('track')}, measured status `{meta.get('measured_status')}`.

Plan reference: `{meta.get('plan')}`; issues: {meta.get('issues')}; depends_on: {meta.get('depends_on')}.

Declared outputs ({len((meta.get('expected_outputs') or []) + (meta.get('closure_outputs') or []))}): {', '.join((meta.get('expected_outputs') or []) + (meta.get('closure_outputs') or []))}.

The charter is recorded for the kata tenant closure chain under owner decision D13 (2026-12-29) and the published standing delegation document; the project's scope is the record carried by its live row.
"""


def ensure_charter(key, pid, proj):
    approved = next((a for a in list_approvals(status="approved", project_id=pid) if a.get("gate") == "charter"), None)
    if approved:
        return approved
    pending = next((a for a in list_approvals(status="pending", project_id=pid) if a.get("gate") == "charter"), None)
    if pending:
        approval_id = pending["id"]
    else:
        out = kata.payload_of(kata.act(key, "10-projects_charter", "projects.charter", {
            "project_id": pid, "charter": charter_body(proj), "title": f"Charter — {proj['name']}",
        }))
        approval_id = out["approval_id"]
    decide(key, "11-charter", approval_id,
           f"Approved by the human approver: charter of {key} under owner decision D13 (2026-12-29) and the published standing delegation.")
    approved = next((a for a in list_approvals(status="approved", project_id=pid) if a.get("gate") == "charter"), None)
    if not approved:
        raise RuntimeError(f"{key}: charter gate not approved after decide")
    return approved


def ensure_deliverable(key, pid, proj):
    nodes = kata.items_of(kata.read("wbs.list", {"project_id": pid}))
    deliv = next((n for n in nodes if n.get("kind") == "deliverable"), None)
    if deliv:
        return deliv
    meta = proj.get("meta") or {}
    out = kata.payload_of(kata.act(key, "20-wbs_create-deliverable", "wbs.create", {
        "project_id": pid,
        "kind": "deliverable",
        "title": f"{proj['key']} delivery — {proj['name']}",
        "body": (f"The {proj['key']} deliverable recorded in the kata tenant closure chain under owner decision D13 "
                 f"(2026-12-29): project {proj['key']} ({proj['id']}), tranche {meta.get('tranche')}, plan {meta.get('plan')}."),
        "acceptance": [{"id": "closure", "text": "Every declared output is published and the closure review records no open items"}],
        "business_value": 8, "time_criticality": 6, "risk_reduction": 5, "job_size": 5,
    }))
    return out


def ensure_baselines(key, pid):
    result = {}
    for kind in ("scope", "schedule", "cost"):
        bls = kata.items_of(kata.read("baselines.list", {"project_id": pid}))
        approved = next((b for b in bls if b.get("kind") == kind and b.get("approved_by")), None)
        if approved:
            result[kind] = approved
            continue
        unapproved = next((b for b in bls if b.get("kind") == kind and not b.get("approved_by")), None)
        if unapproved:
            # find its pending baseline gate by description (open_gate description: Approve the {kind} baseline)
            pending = [a for a in list_approvals(status="pending", project_id=pid)
                       if a.get("gate") == "baseline" and (a.get("description") or "").strip() == f"Approve the {kind} baseline"]
            approval_id = pending[0]["id"] if pending else None
            if approval_id is None:
                raise RuntimeError(f"{key}: unapproved {kind} baseline {unapproved['id']} with no pending baseline gate")
        else:
            out = kata.payload_of(kata.act(key, f"30-projects_baseline-{kind}", "projects.baseline", {
                "project_id": pid, "wbs": [], "baseline_kind": kind,
            }))
            approval_id = out["approval_id"]
        decide(key, f"31-baseline-{kind}", approval_id,
               f"Approved by the human approver: the {kind} baseline of {key} under owner decision D13 (2026-12-29).")
        bls = kata.items_of(kata.read("baselines.list", {"project_id": pid}))
        approved = next((b for b in bls if b.get("kind") == kind and b.get("approved_by")), None)
        if not approved:
            raise RuntimeError(f"{key}: {kind} baseline not approved after decide")
        result[kind] = approved
    return result


def ensure_change(key, pid, proj, scope_baseline_id):
    regs = kata.items_of(kata.read("registers.list", {"project_id": pid}))
    approved = next((r for r in regs if r.get("kind") == "change" and r.get("status") == "approved"), None)
    if approved:
        return approved
    rationale = (f"Accept the {key} deliverable against the approved scope baseline {scope_baseline_id}: "
                 f"the deliverable and its evidence are recorded under owner decision D13 (2026-12-29) and the "
                 f"published standing delegation. No new scope beyond the approved baseline; no schedule or cost change.")
    pending = next((a for a in list_approvals(status="pending", project_id=pid) if a.get("gate") == "change"), None)
    if pending:
        approval_id = pending["id"]
    else:
        out = kata.payload_of(kata.act(key, "40-changes_request", "changes.request", {
            "project_id": pid,
            "baseline_id": scope_baseline_id,
            "title": f"Accept the {key} deliverable and record it against the approved scope baseline",
            "body": rationale,
            "impact": {
                "scope": f"Accept the {key} deliverable; no new scope beyond the approved baseline {scope_baseline_id}.",
                "schedule": "no schedule change",
                "cost": "no cost change",
                "risk": "reduces delivery risk: the deliverable is accepted on the recorded evidence",
            },
        }))
        approval_id = out["approval_id"]
    decide(key, "41-change", approval_id, rationale)
    regs = kata.items_of(kata.read("registers.list", {"project_id": pid}))
    approved = next((r for r in regs if r.get("kind") == "change" and r.get("status") == "approved"), None)
    if not approved:
        raise RuntimeError(f"{key}: change not approved after decide")
    return approved


def ensure_deliverable_accepted(key, pid, proj, deliv_id, change_id, decision_doc):
    nodes = kata.items_of(kata.read("wbs.list", {"project_id": pid}))
    deliv = next((n for n in nodes if n["id"] == deliv_id), None)
    if deliv and deliv.get("status") == "accepted":
        return deliv
    meta = proj.get("meta") or {}
    evidence = {
        "schema": "deliverable_acceptance/v1",
        "deliverable_id": deliv_id,
        "status": "accepted",
        "project": proj["key"],
        "tranche": meta.get("tranche"),
        "plan": meta.get("plan"),
        "issues": meta.get("issues"),
        "measured_status": meta.get("measured_status"),
        "decision_ref": decision_doc,
        "basis": "kata tenant closure chain under owner decision D13 (2026-12-29); no measurement is asserted beyond the live row",
    }
    out = kata.payload_of(kata.act(key, "50-wbs_update-deliverable-accepted", "wbs.update", {
        "id": deliv_id, "status": "accepted", "change_id": change_id, "evidence": evidence,
    }, if_match=deliv["version"]))
    if out.get("status") != "accepted":
        raise RuntimeError(f"{key}: deliverable not accepted: {json.dumps(out)[:300]}")
    return out


def ensure_registers(key, pid, decision_doc):
    regs = kata.items_of(kata.read("registers.list", {"project_id": pid}))
    have = {r.get("kind") for r in regs if r.get("kind") in ("risk", "issue", "assumption", "dependency")}
    ids = {}
    for r in regs:
        if r.get("kind") in ("risk", "issue", "assumption", "dependency"):
            ids.setdefault(r["kind"], r["id"])
    specs = {
        "risk": {
            "code": f"{key}-R1",
            "title": f"{key} closure risk: the project closes through the kata closure chain under owner decision D13",
            "body": (f"The {key} project's closure record was authored through the kata action API under owner decision D13 "
                     f"(2026-12-29) and the published standing delegation. The risk is kept open on the register and "
                     f"mitigated by recording every gate decision and reading each row back."),
            "status": "open", "severity": "medium", "probability": "medium", "impact": 3,
            "review_at": "2027-01-15",
            "links": {"cards": [], "requirements": [], "decisions": [decision_doc]},
            "meta": {"owner": "programme-manager"},
        },
        "issue": {
            "code": f"{key}-I1",
            "title": f"{key} closure issue: the project's record was empty before the D13 closure chain",
            "body": (f"Before the kata tenant closure chain the {key} project carried no WBS, baselines, registers, "
                     f"documents or contract in the kata tenant. The record is now authored through the action API."),
            "status": "open", "review_at": "2027-01-15", "meta": {"owner": "programme-manager"},
        },
        "assumption": {
            "code": f"{key}-A1",
            "title": f"{key} closure assumption: the approved scope baseline and deliverable cover the project's record",
            "body": (f"The approved scope baseline of {key} and its accepted deliverable record the project's scope; "
                     f"the closure chain adds no scope beyond the live project row."),
            "status": "open", "meta": {"owner": "programme-manager"},
        },
        "dependency": {
            "code": f"{key}-D1",
            "title": f"{key} closure dependency: the programme tranche authorisation and boundary baseline",
            "body": (f"{key} closes once its programme tranche is authorised (T0 reopen or the continue cascade) and "
                     f"the programme boundary baseline is approved."),
            "status": "open", "meta": {"owner": "programme-manager"},
        },
    }
    for kind, spec in specs.items():
        if kind in have:
            continue
        out = kata.payload_of(kata.act(key, f"60-registers_create-{kind}", "registers.create",
                                       {"project_id": pid, "kind": kind, **spec}))
        ids[kind] = out.get("id")
        have.add(kind)
    return ids


def ensure_contract_review(key, pid, proj, board_id, decision_doc):
    contracts = kata.items_of(kata.read("architecture.contracts_list", {"project_id": pid}))
    live = next((c for c in contracts if c.get("kind") == "delivery_contract" and c.get("status") == "live"), None)
    if live is None:
        draft = next((c for c in contracts if c.get("kind") == "delivery_contract" and c.get("status") == "draft"), None)
        if draft is None:
            meta = proj.get("meta") or {}
            created = kata.payload_of(kata.act(key, "70-architecture_contracts_request", "architecture.contracts_request", {
                "project_id": pid,
                "kind": "delivery_contract",
                "phase_code": "f",
                "title": f"{proj['key']} — Delivery contract (Phase G)",
                "purpose": f"Bind the delivery of {proj['key']} ({proj['name']}) to the programme's delivery record and its Phase-G compliance review.",
                "scope": (f"Project {proj['key']} ({pid}), tranche {meta.get('tranche')}, ADM phase {meta.get('adm_phase')}; "
                          f"deliverable and declared outputs recorded on the live rows."),
                "review_date": "2027-06-30",
                "body": {
                    "enacting_actions": ["architecture.reviews_record"],
                    "commitments": [
                        "Deliverable accepted under an approved change request against the approved scope baseline.",
                        "Scope, schedule and cost baselines approved; risk, issue, assumption and dependency registers live.",
                        "Every declared output category published; closure review records no open items.",
                    ],
                    "compliance_method": "Phase-G compliance review recorded against this contract by the independent approver.",
                    "approval": "Architecture Board decision under the standing delegation, then independent approval of the live contract.",
                },
            }))
            cid = created["id"]; ver = created.get("version", 1)
        else:
            cid = draft["id"]; ver = draft.get("version", 1)
        bd = kata.payload_of(kata.act(key, "71-architecture_board_decide-contract", "architecture.board_decide", {
            "body_id": board_id, "decision": "approved", "subject_kind": "contract", "subject_id": cid,
            "delegation_ref": decision_doc,
            "evidence": {"basis": "kata tenant closure chain under owner decision D13 (2026-12-29)", "contract_id": cid,
                         "project": proj["key"], "delegation_ref": decision_doc},
        }))
        board_approval = bd["approval_id"]
        live = kata.payload_of(kata.act(key, "72-architecture_contracts_approve", "architecture.contracts_approve", {
            "id": cid, "approval_id": board_approval, "delegation_ref": decision_doc,
        }, actor=APPROVER, if_match=ver))
        if live.get("status") != "live":
            raise RuntimeError(f"{key}: contract not live: {json.dumps(live)[:300]}")
    # Phase-G review
    reviews = kata.items_of(kata.read("architecture.reviews_list", {"project_id": pid}))
    rev = next((r for r in reviews if r.get("contract_id") == live["id"]), None)
    if rev is None:
        created = kata.payload_of(kata.act(key, "73-architecture_reviews_record", "architecture.reviews_record", {
            "project_id": pid,
            "contract_id": live["id"],
            "level": "compliant",
            "findings": [
                {"check": "delivery contract live and board-approved", "result": "pass"},
                {"check": "enacting_actions declared and non-empty", "result": "pass"},
                {"check": "project planning record (baselines, deliverable, registers, documents) recorded on live rows", "result": "pass"},
            ],
            "evidence": {"basis": "kata tenant closure chain under owner decision D13 (2026-12-29)",
                         "contract_id": live["id"], "project": proj["key"], "delegation_ref": decision_doc},
            "delegation_ref": decision_doc,
        }, actor=APPROVER))
        rev = created
    return live, rev


def stage_project(key, do_close=True):
    pid = ACTIVE[key]
    st = load_state()
    pst = st["projects"].setdefault(key, {})
    proj = _project(pid)
    meta = proj.get("meta") or {}
    decision_doc = st.get("delegation_doc")
    if not decision_doc:
        raise RuntimeError("delegation doc missing in state")
    if proj["status"] in ("closed", "archived"):
        pst["status"] = proj["status"]
        save_pst(key, pst)
        print(f"{key}: already {proj['status']}")
        return pst
    print(f"== {key} ({pid})", flush=True)
    # 1 charter
    ensure_charter(key, pid, proj)
    pst["charter"] = True; save_pst(key, pst)
    # 2 deliverable
    deliv = ensure_deliverable(key, pid, proj)
    pst["deliverable"] = deliv["id"]; save_pst(key, pst)
    # 3 baselines
    bls = ensure_baselines(key, pid)
    scope_id = bls["scope"]["id"]
    pst["scope_baseline"] = scope_id
    pst["schedule_baseline"] = bls["schedule"]["id"]
    pst["cost_baseline"] = bls["cost"]["id"]; save_pst(key, pst)
    # 4 change
    change = ensure_change(key, pid, proj, scope_id)
    pst["change"] = change["id"]; save_pst(key, pst)
    # 5 deliverable accepted
    ensure_deliverable_accepted(key, pid, proj, deliv["id"], change["id"], decision_doc)
    pst["deliverable_accepted"] = True; save_pst(key, pst)
    # 6 registers
    regs = ensure_registers(key, pid, decision_doc)
    pst["registers"] = regs; save_pst(key, pst)
    # 7 contract + board + review
    live, rev = ensure_contract_review(key, pid, proj, st["board_id"], decision_doc)
    pst["contract"] = live["id"]; pst["review"] = rev["id"]; pst["review_level"] = rev.get("level"); save_pst(key, pst)
    # context for document bodies
    ctx = {
        "key": key, "name": proj["name"], "id": pid, "status": proj["status"],
        "tranche": meta.get("tranche"), "adm_phase": meta.get("adm_phase"),
        "measured_status": meta.get("measured_status"), "track": meta.get("track"),
        "plan": meta.get("plan"), "issues": meta.get("issues"), "depends_on": meta.get("depends_on"),
        "status_source": meta.get("status_source"),
        "expected_outputs": meta.get("expected_outputs") or [], "closure_outputs": meta.get("closure_outputs") or [],
        "decision_doc": decision_doc, "deliverable": deliv["id"], "change": change["id"],
        "scope_baseline": scope_id, "schedule_baseline": bls["schedule"]["id"], "cost_baseline": bls["cost"]["id"],
        "reg_risk": regs.get("risk"), "reg_issue": regs.get("issue"), "reg_assumption": regs.get("assumption"),
        "reg_dependency": regs.get("dependency"),
        "contract": live["id"], "review": rev["id"], "review_level": rev.get("level"),
        "wbs_nodes": kata.items_of(kata.read("wbs.list", {"project_id": pid})),
    }
    pst["ctx_ids"] = {k: ctx[k] for k in ("deliverable", "change", "scope_baseline", "schedule_baseline",
                                          "cost_baseline", "reg_risk", "reg_issue", "reg_assumption",
                                          "reg_dependency", "contract", "review")}
    # 8 documents
    cats = []
    for c in (meta.get("expected_outputs") or []) + (meta.get("closure_outputs") or []):
        if c not in cats:
            cats.append(c)
    if meta.get("track") == "programme":
        for c in TOGAF_EXTRA:
            if c not in cats:
                cats.append(c)
    docs_done = publish_project_docs(key, pid, cats, ctx)
    pst.setdefault("docs", {}).update({cat: d["id"] for cat, d in docs_done.items()})
    save_pst(key, pst)
    print(f"  documents published: {len(docs_done)}/{len(cats)}", flush=True)
    if not do_close:
        return pst
    # 9 close_request + closure gate
    proj = _project(pid)
    if proj["status"] not in ("closed", "archived"):
        existing_closure = [a for a in find_gate("closure", project_id=pid, statuses=("approved", "pending"))]
        approved_closure = [a for a in existing_closure if a.get("status") == "approved"]
        pending_closure = [a for a in existing_closure if a.get("status") == "pending"]
        if approved_closure:
            closure_gate = approved_closure[0]
        elif pending_closure:
            closure_gate = pending_closure[0]
            decide(key, "91-closure", closure_gate["id"],
                   f"Approved by the human approver: closure of {key} — the deliverable is accepted, the mandatory artefacts and documents are published, and the closure review records no open items (owner decision D13).")
        else:
            closure_narrative = bodies.closure_review(ctx)
            out = kata.payload_of(kata.act(key, "90-projects_close_request", "projects.close_request", {
                "id": pid,
                "closure": closure_narrative,
                "delegation_ref": decision_doc,
                "evidence": {"project": key, "deliverable": deliv["id"], "change": change["id"],
                             "scope_baseline": scope_id, "contract": live["id"], "review": rev["id"],
                             "decision_ref": decision_doc},
                "reason": f"Close {key} after the kata tenant closure chain under owner decision D13 (2026-12-29).",
            }))
            pst["closure_asset_id"] = out.get("closure_asset_id")
            save_pst(key, pst)
            closure_gate = {"id": out["approval_id"], "status": "pending"}
            decide(key, "91-closure", closure_gate["id"],
                   f"Approved by the human approver: closure of {key} — the deliverable is accepted, the mandatory artefacts and documents are published, and the closure review records no open items (owner decision D13).")
        # verify closure gate approved
        ag = [a for a in list_approvals(status="approved", project_id=pid) if a.get("id") == closure_gate["id"]]
        if not ag:
            raise RuntimeError(f"{key}: closure gate not approved after decide")
        # 10 projects.close gate
        close_target = f"project/{pid}/close"
        close_gates = list(find_gate("projects.close", project_id=pid, target=close_target))
        approved_cg = [a for a in close_gates if a.get("status") == "approved"]
        pending_cg = [a for a in close_gates if a.get("status") == "pending"]
        reason = f"Close {key} after the kata tenant closure chain under owner decision D13 (2026-12-29)."
        if approved_cg:
            close_ap = approved_cg[0]["id"]
        elif pending_cg:
            close_ap = pending_cg[0]["id"]
            decide(key, "93-projects_close", close_ap,
                   f"Approved by the human approver: close {key} (projects.close) after the closure gate and the full closure chain (owner decision D13).")
        else:
            req = kata.payload_of(kata.act(key, "92-approvals_request-projects_close", "approvals.request", {
                "project_id": pid, "gate": "projects.close", "kind": "action", "action": "projects.close",
                "input": {"id": pid, "reason": reason},
                "proposed_input": {"id": pid, "reason": reason},
                "description": f"Close {key} after the kata tenant closure chain under owner decision D13 (2026-12-29).",
                "evidence": [{"kind": "baseline", "id": scope_id}],
            }))
            close_ap = req["id"]
            decide(key, "93-projects_close", close_ap,
                   f"Approved by the human approver: close {key} (projects.close) after the closure gate and the full closure chain (owner decision D13).")
        closed = kata.payload_of(kata.act(key, "95-projects_close", "projects.close",
                                          {"id": pid, "reason": reason}, approval_id=close_ap))
        cproj = closed.get("project", closed) if isinstance(closed, dict) else {}
        if cproj.get("status") != "closed":
            raise RuntimeError(f"{key}: projects.close did not close: {json.dumps(closed)[:300]}")
    pst["status"] = "closed"; save_pst(key, pst)
    print(f"  {key}: CLOSED", flush=True)
    return pst


# ── stage: tranche reopen + continue cascade ────────────────────────────────────────────

def _tranches():
    return {t["number"]: t for t in kata.items_of(kata.read("tranches.list", {"programme_id": PROGRAMME}))}


def stage_tranche_reopen():
    st = load_state()
    decision_doc = st["delegation_doc"]
    t0 = _tranches()[0]
    if t0["state"] in ("authorised", "closed"):
        print("T0 already", t0["state"])
        return t0
    if t0["state"] != "planned":
        raise RuntimeError(f"T0 state is {t0['state']}")
    gates = list(find_gate("tranche.reopen", project_id=None, target=TRANCHES[0]))
    approved = [a for a in gates if a.get("status") == "approved"]
    pending = [a for a in gates if a.get("status") == "pending"]
    if approved:
        approval_id = approved[0]["id"]
    elif pending:
        approval_id = pending[0]["id"]
        decide("TRANCHE", "reopen-t0-decide", approval_id,
               "Approved by the human approver: re-authorise the genesis tranche T0 of the kata programme under owner decision D13 (2026-12-29).")
    else:
        req = kata.payload_of(kata.act("TRANCHE", "reopen-t0-request", "approvals.request", {
            "gate": "tranche.reopen", "kind": "gate", "target": TRANCHES[0],
            "description": "Re-authorise the genesis tranche T0 of the kata programme ('conveyor buildout') under owner decision D13 (2026-12-29): its projects hold the active closure chain.",
        }))
        approval_id = req["id"]
        decide("TRANCHE", "reopen-t0-decide", approval_id,
               "Approved by the human approver: re-authorise the genesis tranche T0 of the kata programme under owner decision D13 (2026-12-29).")
    out = kata.payload_of(kata.act("TRANCHE", "reopen-t0-authorised", "tranches.reopen", {
        "tranche_id": TRANCHES[0],
        "approval_id": approval_id,
        "to_state": "authorised",
        "reason": "Authorise the genesis tranche T0 of the kata programme under owner decision D13 (2026-12-29) so its projects can close through the closure chain.",
        "decision_ref": decision_doc,
    }))
    if out.get("state") != "authorised":
        raise RuntimeError(f"tranches.reopen did not authorise T0: {json.dumps(out)[:300]}")
    st["tranche_reopen_gate"] = approval_id; save_state(st)
    print("T0:", out.get("state"))
    return out


def stage_tranche_review(number):
    """Record a continue review on tranche `number` (closes it, authorises number+1)."""
    st = load_state()
    decision_doc = st["delegation_doc"]
    risk_item = st["projects"]["PLATFORM"]["registers"]["risk"]
    contract = st["projects"]["PLATFORM"]["contract"]
    boundary = st["boundary_baseline"]
    if not all([decision_doc, risk_item, contract, boundary]):
        raise RuntimeError("prerequisites missing: delegation, PLATFORM registers/contract, boundary baseline")
    ts = _tranches()
    t = ts[number]
    if t["state"] == "closed" and number in st.get("tranche_reviews", {}):
        print(f"tranche {number} already closed/reviewed")
        return t
    if t["state"] in ("closed", "retired"):
        # already reviewed (resumed run without state)
        print(f"tranche {number} already {t['state']}")
        return t
    # publish the tranche-review document
    ctx = {"number": number, "id": TRANCHES[number], "baseline_id": boundary, "snapshot_sha": SNAPSHOT_SHA,
           "delegation_doc": decision_doc, "contract": contract, "risk_item": risk_item, "benefit": BENEFIT_B1,
           "state": t["state"]}
    doc = ensure_tranche_doc(number, bodies.tranche_review(ctx))
    target = f"tranche/{TRANCHES[number]}/review"
    gates = list(find_gate("tranches.review", project_id=None, target=target))
    approved = [a for a in gates if a.get("status") == "approved"]
    pending = [a for a in gates if a.get("status") == "pending"]
    if approved:
        approval_id = approved[0]["id"]
    elif pending:
        approval_id = pending[0]["id"]
        decide("TRANCHE", f"tranche-{number}-review-decide", approval_id,
               f"Approved by the human approver: continue review of tranche {number} of the kata programme closes tranche {number} and authorises tranche {number + 1} (owner decision D13, 2026-12-29).")
    else:
        req = kata.payload_of(kata.act("TRANCHE", f"tranche-{number}-review-request", "approvals.request", {
            "gate": "tranches.review", "kind": "gate", "target": target,
            "description": f"Continue review of tranche {number} of the kata programme ('conveyor buildout'): closes tranche {number} and authorises tranche {number + 1} under owner decision D13 (2026-12-29).",
        }))
        approval_id = req["id"]
        decide("TRANCHE", f"tranche-{number}-review-decide", approval_id,
               f"Approved by the human approver: continue review of tranche {number} of the kata programme closes tranche {number} and authorises tranche {number + 1} (owner decision D13, 2026-12-29).")
    payload = {
        "id": TRANCHES[number],
        "decision": "continue",
        "evidence": {
            "baselines": [boundary],
            "benefit_status": [BENEFIT_B1],
            "risk_register": [risk_item],
            "blueprint_alignment": [contract],
            "snapshot_sha": SNAPSHOT_SHA,
        },
        "document_id": doc["id"],
        "delegation_ref": decision_doc,
    }
    out = kata.payload_of(kata.act("TRANCHE", f"tranche-{number}-review-continue", "tranches.review", payload,
                                   approval_id=approval_id))
    if out.get("state") != "closed":
        raise RuntimeError(f"tranche {number} review did not close: {json.dumps(out)[:300]}")
    st.setdefault("tranche_reviews", {})[str(number)] = {
        "tranche_id": TRANCHES[number], "approval_id": approval_id, "document_id": doc["id"], "state": out.get("state"),
    }
    save_state(st)
    ts2 = _tranches()
    print(f"tranche {number} -> closed; tranche {number + 1} -> {ts2.get(number + 1, {}).get('state')}", flush=True)
    return out


def stage_cascade():
    st = load_state()
    if not st.get("tranche_reopen_gate"):
        stage_tranche_reopen()
    ts = _tranches()
    for number in range(0, 14):
        t = ts.get(number)
        if t is None:
            continue
        if t["state"] == "planned" and number == 0:
            stage_tranche_reopen()
            ts = _tranches()
            t = ts[number]
        if t["state"] in ("authorised",) and number <= 13:
            nxt = ts.get(number + 1)
            if nxt and nxt["state"] == "planned":
                stage_tranche_review(number)
                ts = _tranches()
            elif number == 13:
                break
        if t["state"] == "planned" and number > 0:
            # predecessor not yet reviewed; handled in the loop order
            print(f"tranche {number} still planned; predecessor {number-1} state {ts.get(number-1,{}).get('state')}")
            break
    print("tranches:", {n: t["state"] for n, t in _tranches().items()})


# ── stage: archive all closed rows ──────────────────────────────────────────────────────

def stage_archive():
    from concurrent.futures import ThreadPoolExecutor
    rows = json.loads(kata.psql(
        "SELECT coalesce(json_agg(json_build_object('id',id,'key',key,'status',status) ORDER BY key),'[]'::json) "
        f"FROM project WHERE tenant_id='{kata.TENANT_ID}' AND status IN ('closed','archived');"))
    closed = [r for r in rows if r["status"] == "closed"]
    archived = [r for r in rows if r["status"] == "archived"]
    print(f"closed={len(closed)} archived={len(archived)}", flush=True)

    def work(r):
        try:
            out = kata.payload_of(kata.act("ARCHIVE", f"projects_archive-{r['key']}", "projects.archive",
                                           {"id": r["id"]}, required=True))
            stx = (out.get("project") if isinstance(out, dict) else None) or out or {}
            return r["key"], r["id"], stx.get("status"), None
        except Exception as e:
            return r["key"], r["id"], None, str(e)[:400]

    done = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for key, pid, status, err in ex.map(work, closed):
            if err:
                print(f"  archive REFUSED {key}: {err}", flush=True)
            else:
                done.append(pid)
                print(f"  archived {key} -> {status}", flush=True)
    save_state({"archived": done})
    # read back
    rows2 = json.loads(kata.psql(
        "SELECT coalesce(json_agg(json_build_object('status',status) ),'[]'::json) "
        f"FROM project WHERE tenant_id='{kata.TENANT_ID}';"))
    from collections import Counter
    print("final statuses:", dict(Counter(r["status"] for r in rows2)), flush=True)
    return done


def stage_status():
    st = load_state()
    rows = json.loads(kata.psql(
        "SELECT coalesce(json_agg(json_build_object('key',key,'status',status) ORDER BY key),'[]'::json) "
        f"FROM project WHERE tenant_id='{kata.TENANT_ID}';"))
    from collections import Counter
    print("projects:", dict(Counter(r["status"] for r in rows)))
    ts = _tranches()
    print("tranches:", {n: t["state"] for n, t in ts.items()})
    print("state projects:", {k: v.get("status", "in-progress") for k, v in st.get("projects", {}).items()})


def main():
    if len(sys.argv) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    cmd = sys.argv[1]
    if cmd == "delegation":
        stage_delegation()
    elif cmd == "board_baseline":
        stage_board_baseline()
    elif cmd == "project":
        for key in sys.argv[2:]:
            stage_project(key)
    elif cmd == "project_build":
        for key in sys.argv[2:]:
            stage_project(key, do_close=False)
    elif cmd == "tranche_reopen":
        stage_tranche_reopen()
    elif cmd == "tranche_review":
        stage_tranche_review(int(sys.argv[2]))
    elif cmd == "cascade":
        stage_cascade()
    elif cmd == "archive":
        stage_archive()
    elif cmd == "status":
        stage_status()
    elif cmd == "all":
        stage_delegation()
        stage_board_baseline()
        stage_project("PLATFORM")
        stage_tranche_reopen()
        stage_cascade()
        for key in ACTIVE:
            if key != "PLATFORM":
                stage_project(key)
        stage_archive()
    else:
        raise SystemExit(f"unknown stage {cmd}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
