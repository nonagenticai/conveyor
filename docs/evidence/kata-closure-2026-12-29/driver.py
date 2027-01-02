#!/usr/bin/env python3
"""WS-12 / D13 — kata tenant closure chain driver (live record via conveyor action API).

Stages (argv[1], required; without one the driver prints this usage, contacts nothing and exits 2):
  delegation | board_baseline | project <KEY> | project_build <KEY> | tranche_reopen | cascade |
  tranche_review <N> | archive | status | all
Every stage except `status` writes to the live kata tenant.
Every act is idempotent: it reads the live record first and skips what already exists.

The driver decides nothing and never acts as the approver. It opens a gate, then stops with exit 3
until someone else has decided it; run the stage again afterwards. The tranche stages stop at T10,
where the written delegation stops. This is NOT the version that ran on 2026-12-29: that one decided
its own gates through the approver account and went on to T12 (README.md, SUMMARY.md).
Evidence under `$KATA_WORK_DIR/acts/<KEY>/` (default `/tmp/kata-d13/acts`); state in
`$KATA_STATE` (default `$KATA_WORK_DIR/STATE.json`). Host and SSH key come from
`CONVEYOR_HOST` and `CONVEYOR_SSH_KEY`.
"""
import json, os, sys, time, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import kata
import bodies

STATE_PATH = pathlib.Path(os.environ.get("KATA_STATE", str(kata.WORK / "STATE.json")))
EVID = kata.EVID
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

# The delegation document covers the continue reviews of T0-T10 and authorising T1-T11.
LAST_DELEGATED_REVIEW = 10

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
    return kata.approvals(status, project_id)


def find_gate(gate, project_id=None, target=None, statuses=("pending", "approved")):
    for status in statuses:
        for a in list_approvals(status=status, project_id=project_id):
            if a.get("gate") != gate:
                continue
            if target is not None and a.get("target") != target:
                continue
            yield a


# ── stage: delegation decision document ──────────────────────────────────────────────────

def stage_delegation():
    """Find the published delegation. The run it covers must not write or approve it."""
    st = load_state()
    docs = kata.items_of(kata.read("documents.list", {"project_id": PLATFORM, "category": "decision", "limit": 100}))
    pub = [d for d in docs if d.get("category") == "decision" and d.get("published_at") and d.get("project_id") == PLATFORM]
    if not pub:
        raise kata.NeedsDecision(
            "no published delegation document: the owner writes and publishes it, not this driver")
    st["delegation_doc"] = pub[0]["id"]; save_state(st)
    print("delegation doc:", pub[0]["id"])
    return pub[0]["id"]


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
            "commissioning_authority": "Owner — kata tenant programme 01a232e3-e2eb-7002-9473-e214f2553eee, owner decision D13 (2026-12-29).",
            "decision_limits": {
                "scope": "delivery contracts and compliance reviews of kata programme projects",
                "cost": "no spend decision above the recorded baseline",
                "change": "scope changes through approved change requests only",
            },
            "members": [
                {"role": "chair", "name": "conveyor-approver"},
                {"role": "owner", "name": "programme owner"},
                {"role": "secretary", "name": "programme-manager"},
            ],
        })
        body = kata.payload_of(created)
    body_id = body["id"]
    if body.get("status") != "active":
        raise kata.NeedsDecision(f"board {body_id} is not active: its activation is a board decision")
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
        raise kata.NeedsDecision(f"boundary baseline {bid} needs an independent approval")
    if not boundary.get("approved_by"):
        raise RuntimeError(f"boundary baseline not approved: {json.dumps(boundary)[:400]}")
    st["boundary_baseline"] = boundary["id"]
    save_state(st)
    print("boundary baseline:", boundary["id"], "approved_by", boundary["approved_by"])
    return body_id, boundary["id"]


# ── documents ────────────────────────────────────────────────────────────────────────────

def _ensure_publish(key, label, doc_id, ver, project_id, description):
    """Open the documents.publish gate of doc_id once; publish after someone else approved it."""
    target = f"document/{doc_id}"
    gate = next(find_gate("documents.publish", project_id=project_id, target=target,
                          statuses=("approved", "pending")), None)
    if gate is None:
        req_payload = {"gate": "documents.publish", "kind": "gate", "target": target, "description": description}
        if project_id:
            req_payload["project_id"] = project_id
        gate = kata.payload_of(kata.act(key, f"{label}-request", "approvals.request", req_payload))
    kata.require_approved(gate["id"])
    out = kata.payload_of(kata.act(key, f"{label}-publish", "documents.publish",
                                   {"id": doc_id, "publish": True}, if_match=ver))
    if not out.get("published_at"):
        raise RuntimeError(f"{key} {label}: publish did not publish: {json.dumps(out)[:300]}")
    return out


def ensure_project_doc(key, pid, category, body):
    """Compose one project document as the service actor and publish it once its gate is approved."""
    created = kata.act(key, f"doc-{category}-compose", "documents.compose", {
        "title": f"{key} — {bodies.TITLES[category]}",
        "project_id": pid,
        "body": body,
        "category": category,
        "unit": key,
    })
    draft = kata.payload_of(created)
    return _ensure_publish(key, f"doc-{category}", draft["id"], draft.get("version", 1), pid,
                           f"Publish the {key} {category} document for the project's closure package (owner decision D13).")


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
                                  f"Publish the {key} {cat} document for the project's closure package (owner decision D13).")
            return cat, out
        out = ensure_project_doc(key, pid, cat, bodies.BUILDERS[cat](ctx))
        return cat, out

    result = {c: pub[c] for c in cats if c in pub}
    if todo:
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
        })
        draft = kata.payload_of(created)
    doc_id = draft["id"]; ver = draft.get("version", 1)
    return _ensure_publish("TRANCHE", f"tranche-{number}-publish", doc_id, ver, None,
                           f"Publish the tranche {number} end-of-tranche review document of the kata programme (owner decision D13).")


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
    kata.require_approved(approval_id)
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
        kata.require_approved(approval_id)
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
    kata.require_approved(approval_id)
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
        raise kata.NeedsDecision(
            f"{key}: delivery contract {cid} needs a board decision and an independent approval")
    # Phase-G review
    reviews = kata.items_of(kata.read("architecture.reviews_list", {"project_id": pid}))
    rev = next((r for r in reviews if r.get("contract_id") == live["id"]), None)
    if rev is None:
        raise kata.NeedsDecision(
            f"{key}: contract {live['id']} needs a compliance review by an independent reviewer")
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
            closure_gate = next(filter(kata.person_approved, approved_closure), approved_closure[0])
            kata.require_approved(closure_gate["id"])
        elif pending_closure:
            closure_gate = pending_closure[0]
            kata.require_approved(closure_gate["id"])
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
            kata.require_approved(closure_gate["id"])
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
            close_ap = next(filter(kata.person_approved, approved_cg), approved_cg[0])["id"]
            kata.require_approved(close_ap)
        elif pending_cg:
            close_ap = pending_cg[0]["id"]
            kata.require_approved(close_ap)
        else:
            req = kata.payload_of(kata.act(key, "92-approvals_request-projects_close", "approvals.request", {
                "project_id": pid, "gate": "projects.close", "kind": "action", "action": "projects.close",
                "input": {"id": pid, "reason": reason},
                "proposed_input": {"id": pid, "reason": reason},
                "description": f"Close {key} after the kata tenant closure chain under owner decision D13 (2026-12-29).",
                "evidence": [{"kind": "baseline", "id": scope_id}],
            }))
            close_ap = req["id"]
            kata.require_approved(close_ap)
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
        kata.require_approved(approval_id)
    else:
        req = kata.payload_of(kata.act("TRANCHE", "reopen-t0-request", "approvals.request", {
            "gate": "tranche.reopen", "kind": "gate", "target": TRANCHES[0],
            "description": "Re-authorise the genesis tranche T0 of the kata programme ('conveyor buildout') under owner decision D13 (2026-12-29): its projects hold the active closure chain.",
        }))
        approval_id = req["id"]
        kata.require_approved(approval_id)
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
    if not 0 <= number <= LAST_DELEGATED_REVIEW:
        raise kata.NeedsDecision(
            f"tranche {number} is outside the delegation (reviews of T0-T{LAST_DELEGATED_REVIEW})")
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
        approval_id = next(filter(kata.person_approved, approved), approved[0])["id"]
        kata.require_approved(approval_id)
    elif pending:
        approval_id = pending[0]["id"]
        kata.require_approved(approval_id)
    else:
        req = kata.payload_of(kata.act("TRANCHE", f"tranche-{number}-review-request", "approvals.request", {
            "gate": "tranches.review", "kind": "gate", "target": target,
            "description": f"Continue review of tranche {number} of the kata programme ('conveyor buildout'): closes tranche {number} and authorises tranche {number + 1} under owner decision D13 (2026-12-29).",
        }))
        approval_id = req["id"]
        kata.require_approved(approval_id)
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
    for number in range(0, LAST_DELEGATED_REVIEW + 1):
        t = ts.get(number)
        if t is None:
            continue
        if t["state"] == "planned" and number == 0:
            stage_tranche_reopen()
            ts = _tranches()
            t = ts[number]
        if t["state"] == "authorised":
            nxt = ts.get(number + 1)
            if nxt and nxt["state"] == "planned":
                stage_tranche_review(number)
                ts = _tranches()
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
    try:
        sys.exit(main())
    except kata.NeedsDecision as error:
        print(f"STOPPED, needs a decision: {error}", file=sys.stderr)
        sys.exit(3)
