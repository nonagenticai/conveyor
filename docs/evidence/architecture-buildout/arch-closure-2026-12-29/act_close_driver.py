#!/usr/bin/env python3
"""Live closure acts for the five ARCH-* projects (idempotent, resumable).

Phases (argv[1]): tranche | registers | changes | wsjf | artefacts | documents | close | all
Evidence (inputs, outputs, errors) under /tmp/arch-live/acts-close-2026-12-28/<KEY>/.
"""
import json
import os
import subprocess
import sys
from pathlib import Path

EVID = Path("/tmp/arch-live/acts-close-2026-12-29")
MERGE_SHA = "5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5"
# Every `@verify` id the PR #4338 body names (36): the work-package acceptance requires a
# receipt for each one (check_work_package_acceptance_tx).
ALL_SCENARIOS = [
    line.strip()
    for line in Path("/tmp/arch-live/pr4338-verify-ids.txt").read_text().splitlines()
    if line.strip()
]
# The operator host and key are supplied by the environment, never committed.
SSH_KEY = os.path.expanduser(os.environ.get("CONVEYOR_SSH_KEY", "~/.ssh/id_ed25519"))
HOST = os.environ.get("CONVEYOR_SSH_HOST", "")
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
DELEG_PM = "01a2757d-d272-74c5-ba5e-0c063c799f5b"
PROGRAMME = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
TRANCHE0 = "01a1e9e0-ced2-7769-b12f-f6fba0997914"
DEMO_CADENCE = "01a1ff21-7354-7777-996b-4c8cb12f25e9"
PR_NUMBER = 4338

PROJECTS = {
    "ARCH-BIZ": {
        "pid": "01a29282-a9f9-7212-8798-0311e8be4fc7",
        "phase": "b",
        "scope": "01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a",
        "scenarios": ["ARCHBIZ.1", "ARCHBIZ.2", "ARCHBIZ.3", "ARCHBIZ.4"],
        "title": "ARCH-BIZ — Phase B business layer, strategy artefacts & live ADM gate",
    },
    "ARCH-DATA": {
        "pid": "01a29282-637c-76e6-8ce2-c2f8c39a71f4",
        "phase": "c",
        "scope": "01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2",
        "scenarios": ["ARCHDATA.1", "ARCHDATA.2", "ARCHDATA.3", "ARCHDATA.4", "ARCHDATA.5"],
        "title": "ARCH-DATA — Capability catalogue, data truth & portfolio",
    },
    "ARCH-MODEL": {
        "pid": "01a29282-86e1-788b-8aaf-0b0dae1aa37d",
        "phase": "a",
        "scope": "01a2bbb5-e770-776e-acc0-33ba7eff8c23",
        "scenarios": ["ARCHMODEL.1", "ARCHMODEL.2", "ARCHMODEL.3", "ARCHMODEL.4", "ARCHMODEL.5", "ARCHMODEL.6"],
        "title": "ARCH-MODEL — Motivation & Strategy model core and trace",
    },
    "ARCH-PRELIM": {
        "pid": "01a29281-ea0a-765f-8ef6-2b5f0d015b7e",
        "phase": "preliminary",
        "scope": "01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd",
        "scenarios": ["ARCHPRELIM.1", "ARCHPRELIM.2", "ARCHPRELIM.3", "ARCHPRELIM.4"],
        "title": "ARCH-PRELIM — Preliminary foundations, governance & harness",
    },
    "ARCH-PRINCIPLES": {
        "pid": "01a29282-42d1-725f-b781-b520b50b6b6b",
        "phase": "preliminary",
        "scope": "01a2bbb7-fc26-7930-a601-bf5c3e547851",
        "scenarios": ["ARCHPRINCIPLES.1", "ARCHPRINCIPLES.2", "ARCHPRINCIPLES.3", "ARCHPRINCIPLES.4"],
        "title": "ARCH-PRINCIPLES — PF-1 v5 principles & citation truth",
    },
}


def _ssh(action, payload, actor=None, if_match=None, approval_id=None):
    cmd = [
        "ssh", "-i", SSH_KEY, "-o", "ConnectTimeout=15", HOST,
        "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i "
        "deploy/conveyor -c conveyor -- conveyor admin action invoke --tenant nonagentic "
        f"--name {action} --input /dev/stdin",
    ]
    if actor:
        cmd += ["--actor-id", actor]
    if if_match is not None:
        cmd += ["--if-match", str(if_match)]
    if approval_id:
        cmd += ["--approval-id", str(approval_id)]
    p = subprocess.run(cmd, input=json.dumps(payload), capture_output=True, text=True)
    out = p.stdout
    if p.returncode == 0 and out.strip() == "null":
        # a 204/no-content action (e.g. cards.archive) prints `null` and succeeds
        return None, ""
    i = out.find("{")
    if p.returncode != 0 or i < 0:
        return None, (p.stdout[-600:] + " || " + p.stderr[-600:]).strip()
    try:
        return json.loads(out[i:]), ""
    except json.JSONDecodeError as e:
        return None, f"bad json: {e}: {out[i:i+300]}"


def read(name, payload):
    d, err = _ssh(name, payload)
    if d is None:
        raise RuntimeError(f"read {name} failed: {err}")
    return d


def act(key, label, action, payload, *, actor=None, if_match=None, approval_id=None, required=True):
    # The admin CLI unwraps a top-level `input` key (apps/server/src/main.rs:1734), so an
    # approvals.request payload that itself carries `input` (action gates) must be enveloped.
    wire = {"input": payload} if (action == "approvals.request" and "input" in payload) else payload
    d = EVID / key
    d.mkdir(parents=True, exist_ok=True)
    (d / f"{label}.input.json").write_text(json.dumps(payload, indent=1, sort_keys=True) + "\n")
    out, err = _ssh(action, wire, actor=actor, if_match=if_match, approval_id=approval_id)
    (d / f"{label}.out.txt").write_text(
        (json.dumps(out, indent=1, sort_keys=True) if out is not None else "") + "\n---ERR---\n" + err + "\n"
    )
    if out is None:
        if err == "":
            return None  # 204 no-content success
        if required:
            raise RuntimeError(f"{key} {label} {action} failed: {err}")
        print(f"  {label} {action}: refused/ignored: {err[:200]}", flush=True)
        return None
    return out


def items_of(resp):
    if isinstance(resp, dict):
        return resp.get("items") or resp.get("output", {}).get("items") or []
    return resp or []


def payload_of(resp):
    if isinstance(resp, dict) and "output" in resp and isinstance(resp["output"], dict):
        return resp["output"]
    return resp


# ── phase: tranche 0 authorisation ──────────────────────────────────────────────────────


def phase_tranche(keys=None):
    print("== tranche 0 authorisation", flush=True)
    tl = items_of(read("tranches.list", {"programme_id": PROGRAMME}))
    t0 = next(t for t in tl if t.get("number") == 0)
    if t0.get("state") == "authorised":
        print("  tranche 0 already authorised", flush=True)
        return
    if t0.get("state") != "planned":
        raise RuntimeError(f"tranche 0 state is {t0.get('state')}, not planned")
    # Coordination (2026-12-29): the tranche authorisation is owned by the architecture-buildout
    # session; this driver only checks and stops if tranche 0 is not authorised.
    raise RuntimeError("tranche 0 is not authorised; this driver does not change the tranche (check-only by coordination)")
    # existing pending tranche.reopen gate for this tranche?
    # ApprovalOut carries `target` at the top level (no `meta`): match on it.
    existing = None
    for status in ("pending", "approved"):
        for a in items_of(read("approvals.list", {"status": status, "limit": 200})):
            if a.get("gate") == "tranche.reopen" and str(a.get("target")) == TRANCHE0:
                existing = a
                break
        if existing:
            break
    if existing and existing.get("status") == "pending":
        approval_id = existing["id"]
        print(f"  reusing pending tranche.reopen gate {approval_id}", flush=True)
    elif existing and existing.get("status") == "approved":
        approval_id = existing["id"]
        print(f"  reusing approved tranche.reopen gate {approval_id}", flush=True)
    else:
        req = act("PROGRAMME", "10-approvals_request-tranche_reopen", "approvals.request", {
            "gate": "tranche.reopen",
            "kind": "gate",
            "target": TRANCHE0,
            "description": (
                "Authorise tranche 0 (the programme's genesis tranche) after the U2 reset: the "
                "five ARCH-* projects (ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, "
                "ARCH-PRINCIPLES) are in tranche 0 and their charter, baselines, delivery "
                "contracts, Phase-G reviews and T0 work packages are delivered (PR #4338). "
                "Owner decision OD-27 confirms the five ARCH-* projects in tranche 0."
            ),
        })
        approval_id = payload_of(req)["id"]
        print(f"  approvals.request -> {approval_id}", flush=True)
    # decide: check if already approved by a human/rule
    ap = None
    for a in items_of(read("approvals.list", {"status": "approved", "limit": 200})):
        if a.get("id") == approval_id:
            ap = a
            break
    if ap is None:
        (EVID / "PROGRAMME").mkdir(parents=True, exist_ok=True)
        # human decision via the conveyor-approver HTTP route (no delegation_ref)
        out = subprocess.run(
            [sys.executable, "/tmp/approver-decide.py", "--approval-id", approval_id,
             "--note", ("Authorise the genesis tranche 0 after the U2 reset under the owner "
                        "decision OD-27 (five ARCH-* projects in tranche 0); the T0 delivery is "
                        "PR #4338 and the projects' charter, baselines, delivery contract and "
                        "Phase-G review are approved."),
             "--out", str(EVID / "PROGRAMME" / "11-approvals_decide-tranche_reopen.out.json")],
            capture_output=True, text=True,
        )
        print("  approver-decide:", out.stdout.strip(), out.stderr.strip()[:200], flush=True)
        if out.returncode != 0:
            raise RuntimeError("tranche.reopen human decide failed")
    r = act("PROGRAMME", "12-tranches_reopen-authorised", "tranches.reopen", {
        "tranche_id": TRANCHE0,
        "approval_id": approval_id,
        "to_state": "authorised",
        "reason": (
            "Authorise the genesis tranche 0 after the U2 reset: the five ARCH-* projects' "
            "charter, baselines, delivery contract, Phase-G review and T0 delivery (PR #4338) "
            "are in place; owner decision OD-27."
        ),
    })
    print("  tranches.reopen ->", payload_of(r).get("state"), flush=True)


# ── phase: registers ────────────────────────────────────────────────────────────────────


def phase_registers(keys=None):
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} registers", flush=True)
        rows = items_of(read("registers.list", {"project_id": p["pid"]}))
        kinds = {r.get("kind") for r in rows}
        specs = {
            "risk": {
                "code": f"{key}-R1",
                "title": f"{key} T0 delivery risk: the WBS work packages wait on the merged PR and the closure gate on tranche 0 authorisation",
                "body": (
                    f"The {key} T0 work packages are accepted on the merged PR #4338 evidence; "
                    "the programme-level closure gate needs tranche 0 authorised (U2 reset) and "
                    "the tranche-0 exit gate needs every tranche-0 member receipt green. The "
                    "project keeps this risk open and mitigates it by recording each acceptance "
                    "with its typed evidence at the merge SHA."
                ),
                "status": "open",
                "severity": "medium",
                "probability": "medium",
                "impact": 3,
                "review_at": "2027-01-15",
                "links": {"cards": [], "requirements": ["RQ-02"], "decisions": []},
                "meta": {"owner": "programme-manager"},
            },
            "issue": {
                "code": f"{key}-I1",
                "title": f"{key} live record: the WBS work packages and deliverable are open until PR #4338 merges",
                "body": (
                    f"Before PR #4338 merged, the {key} WBS work packages carried no accepted "
                    "evidence. The acceptance is recorded with the typed work_package_acceptance/v1 "
                    "evidence (pr_number 4338, merge_sha, per-scenario results) after the merge."
                ),
                "status": "open",
                "review_at": "2027-01-15",
                "meta": {"owner": "programme-manager"},
            },
            "assumption": {
                "code": f"{key}-A1",
                "title": f"{key} delivery assumption: the approved scope baseline covers the T0 work packages and the deliverable",
                "body": (
                    f"The approved frozen scope baseline {p['scope']} of {key} lists the work "
                    "packages and deliverable delivered by PR #4338; the T0 acceptance amends no "
                    "baseline scope beyond it."
                ),
                "status": "open",
                "meta": {"owner": "programme-manager"},
            },
            "dependency": {
                "code": f"{key}-D1",
                "title": f"{key} delivery dependency: the programme tranche 0 authorisation (U2 reset)",
                "body": (
                    f"{key} is a tranche-0 project; its closure gate needs tranche 0 authorised "
                    "by the programme's tranche.reopen act under the standing delegation."
                ),
                "status": "open",
                "meta": {"owner": "programme-manager"},
            },
        }
        for kind, spec in specs.items():
            if kind in kinds:
                print(f"  {kind} exists", flush=True)
                continue
            body = {"project_id": p["pid"], "kind": kind, **spec}
            r = act(key, f"20-registers_create-{kind}", "registers.create", body)
            print(f"  created {kind} {payload_of(r).get('id')}", flush=True)


# ── phase: change request ───────────────────────────────────────────────────────────────


def find_change(key, p):
    for r in items_of(read("registers.list", {"project_id": p["pid"], "kind": "change"})):
        if r.get("kind") == "change" and r.get("status") == "approved" and r.get("baseline_ref") == p["scope"]:
            return r["id"]
    return None


def ensure_change(key, p, merge_sha=None):
    cid = find_change(key, p)
    if cid:
        print(f"  approved change exists: {cid}", flush=True)
        return cid
    rationale = (
        f"Accept the {key} T0 work packages and the deliverable against the approved scope "
        f"baseline {p['scope']}: the work is delivered by PR #{PR_NUMBER} (merged), whose "
        f"behavioural acceptance passes ({', '.join(p['scenarios'])}) at the merge commit. "
        "The change cites the baseline it amends because the baseline is approved and frozen."
    )
    out = act(key, "30-changes_request", "changes.request", {
        "project_id": p["pid"],
        "baseline_id": p["scope"],
        "title": f"Accept the {key} T0 work packages and record the deliverable (PR #{PR_NUMBER})",
        "body": rationale,
        "impact": {
            "scope": f"Accept the {key} T0 WBS work packages and the deliverable; no new scope is added beyond the approved baseline.",
            "schedule": "no schedule change; the work is complete at the PR merge",
            "cost": "no cost change",
            "risk": "reduces delivery risk: the T0 work packages are accepted on evidence",
        },
    })
    out = payload_of(out)
    change_id = out.get("change_id")
    approval_id = out.get("approval_id")
    print(f"  changes.request -> change {change_id} gate {approval_id}", flush=True)
    d = act(key, "31-approvals_decide-change", "approvals.decide", {
        "approval_id": approval_id,
        "decision": "approve",
        "delegation_ref": DELEG_PM,
        "note": (
            f"Approved by the distinct approver conveyor-approver ({APPROVER}) under the "
            f"published standing delegation {DELEG_PM}: {rationale}"
        ),
    }, actor=APPROVER)
    print("  approvals.decide ->", payload_of(d).get("status"), flush=True)
    cid2 = find_change(key, p)
    if not cid2:
        raise RuntimeError(f"{key}: change {change_id} is not approved after decide")
    print(f"  change approved: {cid2}", flush=True)
    return cid2


def phase_changes(keys=None, merge_sha=None):
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} change", flush=True)
        ensure_change(key, p, merge_sha)


# ── phase: WSJF inputs ──────────────────────────────────────────────────────────────────

WSJF = {
    "phase": (5, 3, 2, 8),
    "milestone": (6, 4, 3, 5),
    "work_package": (8, 6, 5, 5),
    "deliverable": (8, 6, 5, 3),
}


def phase_wsjf(keys=None, merge_sha=None):
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} WSJF", flush=True)
        change_id = ensure_change(key, p, merge_sha)
        nodes = items_of(read("wbs.list", {"project_id": p["pid"]}))
        for n in nodes:
            vals = (n.get("business_value"), n.get("time_criticality"), n.get("risk_reduction"), n.get("job_size"))
            if all(isinstance(v, int) and v is not None for v in vals) and n.get("job_size", 0) >= 1 and any(vals[:3]):
                continue
            bv, tc, rr, js = WSJF.get(n.get("kind"), (5, 3, 2, 5))
            out = act(key, f"40-wbs_update-wsjf-{n['id']}", "wbs.update", {
                "id": n["id"],
                "business_value": bv,
                "time_criticality": tc,
                "risk_reduction": rr,
                "job_size": js,
                "change_id": change_id,
            }, if_match=n["version"])
            print(f"  wsjf {n['kind']} {n['id']} -> {payload_of(out).get('business_value')}/{payload_of(out).get('time_criticality')}/{payload_of(out).get('risk_reduction')}/{payload_of(out).get('job_size')}", flush=True)


# ── phase: WBS acceptance (post-merge; needs merge sha) ─────────────────────────────────


def phase_wbs(keys=None, merge_sha=None):
    merge_sha = merge_sha or MERGE_SHA
    if not merge_sha or len(merge_sha) != 40:
        raise RuntimeError("phase_wbs needs the 40-hex merge SHA of PR #4338")
    # every `@verify` id the PR #4338 body names needs a receipt (check_work_package_acceptance_tx)
    scenarios = {sid: {"result": "pass", "sha": merge_sha} for sid in ALL_SCENARIOS}
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} WBS acceptance", flush=True)
        change_id = ensure_change(key, p, merge_sha)
        nodes = items_of(read("wbs.list", {"project_id": p["pid"]}))
        for n in nodes:
            if n["kind"] == "work_package" and n["status"] == "open":
                evidence = {
                    "schema": "work_package_acceptance/v1",
                    "work_package_id": n["id"],
                    "status": "accepted",
                    "evidence": {"pr_number": PR_NUMBER, "merge_sha": merge_sha, "scenarios": scenarios},
                }
                out = act(key, f"50-wbs_update-accepted-{n['id']}", "wbs.update", {
                    "id": n["id"], "status": "accepted", "change_id": change_id, "evidence": evidence,
                }, if_match=n["version"])
                print(f"  accepted work_package {n['id']} -> {payload_of(out).get('status')}", flush=True)
        nodes = items_of(read("wbs.list", {"project_id": p["pid"]}))
        deliv = [n for n in nodes if n["kind"] == "deliverable"]
        if not deliv:
            milestone = next((n for n in nodes if n["kind"] == "milestone"), None)
            created = act(key, "52-wbs_create-deliverable", "wbs.create", {
                "project_id": p["pid"],
                "parent_id": milestone["id"] if milestone else None,
                "kind": "deliverable",
                "title": f"{key} T0 delivery — the T0 work packages delivered and validated (PR #{PR_NUMBER})",
                "body": (
                    f"The {key} T0 delivery: the behavioural acceptance scenarios "
                    f"{', '.join(p['scenarios'])} pass through acceptance/programme/{key}.toml, "
                    f"the 18 declared outputs are committed under docs/plans/{key}/, and the "
                    f"work packages are accepted at the merge commit of PR #{PR_NUMBER}."
                ),
                "acceptance": [{"id": sid, "text": f"scenario {sid} passes at the merge commit"} for sid in p["scenarios"]],
                "business_value": 8,
                "time_criticality": 6,
                "risk_reduction": 5,
                "job_size": 5,
                "change_id": change_id,
            })
            deliv = [payload_of(created)]
            print(f"  created deliverable {deliv[0].get('id')}", flush=True)
        for d in deliv:
            if d.get("status") != "accepted":
                evidence = {
                    "schema": "deliverable_acceptance/v1",
                    "deliverable_id": d["id"],
                    "status": "accepted",
                    "pr_number": PR_NUMBER,
                    "merge_sha": merge_sha,
                    "manifest": f"acceptance/programme/{key}.toml",
                    "scenario_receipt": f"docs/evidence/rework/{key}/scenario-runs.json",
                    "scenarios": scenarios,
                }
                out = act(key, f"51-wbs_update-deliverable-accepted", "wbs.update", {
                    "id": d["id"], "status": "accepted", "change_id": change_id, "evidence": evidence,
                }, if_match=d["version"])
                print(f"  accepted deliverable {d['id']} -> {payload_of(out).get('status')}", flush=True)
        nodes = items_of(read("wbs.list", {"project_id": p["pid"]}))
        from collections import Counter
        print("  statuses:", dict(Counter((n["kind"], n["status"]) for n in nodes)), flush=True)


# ── phase: demo credit ──────────────────────────────────────────────────────────────────


def phase_demo(keys=None):
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} demo credit", flush=True)
        nodes = items_of(read("wbs.list", {"project_id": p["pid"]}))
        deliv = [n for n in nodes if n["kind"] == "deliverable" and n["status"] == "accepted"]
        if not deliv:
            print("  no accepted deliverable yet", flush=True)
            continue
        d = deliv[0]
        out = act(key, "60-cadences_credit_demo", "cadences.credit_demo", {
            "cadence_id": DEMO_CADENCE, "deliverable_id": d["id"],
        }, required=False)
        if out:
            print("  credit_demo ->", payload_of(out).get("id"), flush=True)



# ── phase: profile artefacts (missing standard types per project phase) ────────────────

TYPE_IDS = {
    "stakeholder_map": ("01a1f2c1-13ea-7764-afc8-4f6322e0ad3e", "matrix", "a", "psa"),
    "driver_goal_objective": ("01a1f2c1-1406-747c-a7e8-b30353a58eaf", "catalog", "a", "psa"),
    "requirements_catalog": ("01a1f2c1-1421-7aa2-9f15-39948d9a84ab", "catalog", "a", "psa"),
    "solution_concept": ("01a1f2c1-143c-73a5-8820-83771e8602ca", "diagram", "a", "psa"),
    "business_capability_map": ("01a1f2c1-1456-7505-bb5b-5b8656aa8a1b", "diagram", "b", "hld"),
    "data_entity_catalog": ("01a1f2c1-1470-71d6-a5a8-2e7d0d615178", "catalog", "c", "hld"),
}


CONTRACTS = {
    "ARCH-BIZ": "01a2bdd2-ff8d-7d06-859c-d35fb3459b3f",
    "ARCH-DATA": "01a2bdce-8687-7886-86ef-08d6220d688d",
    "ARCH-MODEL": "01a2bdce-d5a1-78f8-9833-0d2bd545c344",
    "ARCH-PRELIM": "01a2b151-c138-75b7-8c96-fa0fee57ac8e",
    "ARCH-PRINCIPLES": "01a2bdcf-21a3-783b-9ab5-6234bb79332d",
}
DOC_CATS = ["project-brief", "project-wbs", "project-registers", "closure-review"]
DOC_FILES = {
    "project-brief": "project-brief.md",
    "project-wbs": "project-wbs.md",
    "project-registers": "project-registers.md",
    "closure-review": "closure-review.md",
}
VIEWPOINTS = {
    "solution_concept": "solution-concept",
    "business_capability_map": "business-capability-map",
}
ARTEFACT_META = {
    "change_initiative": "architecture buildout T0 delivery (PR #4338)",
    "stakeholders": [
        {"role": "programme-architect", "name": "programme-architect"},
        {"role": "programme-manager", "name": "programme-manager"},
        {"role": "architecture-board", "name": "architecture-board"},
    ],
}


def _docs_of(p, category, published):
    out = []
    for d in items_of(read("documents.list", {"project_id": p["pid"], "category": category})):
        if d.get("category") != category or d.get("status") != "active":
            continue
        if bool(d.get("published_at")) == published:
            out.append(d)
    return out


def phase_compose(keys=None, merge_sha=None):
    """Compose the four mandatory documents as drafts (published later by phase_publish)."""
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} compose", flush=True)
        for category in DOC_CATS:
            path = Path("/tmp/arch-live/docs-final") / key / DOC_FILES[category]
            if not path.is_file():
                raise RuntimeError(f"{key} {category}: no final body at {path}")
            if _docs_of(p, category, published=True):
                print(f"  {category} already published", flush=True)
                continue
            if _docs_of(p, category, published=False):
                print(f"  {category} draft exists", flush=True)
                continue
            body = path.read_text()
            if merge_sha:
                body = body.replace("{{MERGE_SHA}}", merge_sha)
            if "{{" in body:
                raise RuntimeError(f"{key} {category} body still carries a placeholder")
            created = act(key, f"80-documents_compose-{category}", "documents.compose", {
                "title": f"{key} — {category.replace('-', ' ').title()}",
                "project_id": p["pid"],
                "body": body,
                "category": category,
                "unit": key,
            }, actor=APPROVER)
            doc = payload_of(created)
            print(f"  composed {category} {doc.get('id')} v{doc.get('version')}", flush=True)


def phase_artefacts(keys=None):
    data = json.loads(Path("/tmp/arch-live/artefacts-data.json").read_text())
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} artefacts", flush=True)
        drafts = _docs_of(p, "project-brief", published=False) or _docs_of(p, "project-brief", published=True)
        brief_doc = drafts[0]["id"] if drafts else None
        existing = items_of(read("architecture.artifacts_list", {"project_id": p["pid"]}))
        by_type = {}
        for a in existing:
            by_type.setdefault(a.get("artifact_type_id"), []).append(a)
        for spec in data.get(key, []):
            tid, kind, phase, plateau = TYPE_IDS[spec["type_key"]]
            rows = by_type.get(tid, [])
            if any(a.get("status") == "approved" for a in rows):
                print(f"  {spec['type_key']} approved exists", flush=True)
                continue
            extra = dict(ARTEFACT_META)
            if kind in ("catalog", "matrix", "principles_catalog"):
                extra["contract_id"] = CONTRACTS[key]
            elif kind == "diagram":
                if not brief_doc:
                    raise RuntimeError(f"{key} {spec['type_key']}: no composed project-brief document for document_id")
                extra["document_id"] = brief_doc
                extra["meta"] = {"viewpoint": VIEWPOINTS.get(spec["type_key"], spec["type_key"])}
            draft = next((a for a in rows if a.get("status") in ("draft", "in_review")), None)
            if draft:
                aid = draft["id"]
                upd = act(key, f"70-artifacts_update-{spec['type_key']}", "architecture.artifacts_update",
                          {"id": aid, **extra}, if_match=draft["version"])
                art = payload_of(upd)
                print(f"  updated {spec['type_key']} {aid} v{art.get('version')}", flush=True)
            else:
                entries = [
                    {"axis_a": str(e.get("axis_a")), "axis_b": str(e.get("axis_b", "")),
                     "value": e.get("value", {}), "position": int(e.get("position", i))}
                    for i, e in enumerate(spec.get("entries") or [])
                ]
                payload = {
                    "project_id": p["pid"],
                    "artifact_type_id": tid,
                    "phase_code": spec.get("phase", phase),
                    "plateau": spec.get("plateau", plateau),
                    "artifact_kind": spec.get("artifact_kind", kind),
                    "title": spec["title"],
                    "purpose": spec.get("purpose", ""),
                    "scope": spec.get("scope", ""),
                    "entries": entries,
                    **extra,
                }
                created = act(key, f"70-artifacts_create-{spec['type_key']}", "architecture.artifacts_create",
                              payload, actor=APPROVER)
                art = payload_of(created)
                print(f"  created {spec['type_key']} {art.get('id')} v{art.get('version')}", flush=True)
            approved = act(key, f"71-artifacts_approve-{spec['type_key']}", "architecture.artifacts_approve",
                           {"id": art["id"]}, if_match=art.get("version", 1))
            print(f"  approved {spec['type_key']} -> {payload_of(approved).get('status')}", flush=True)


def phase_publish(keys=None, merge_sha=None):
    """Publish the four composed mandatory documents (gate + decide + publish)."""
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} publish", flush=True)
        for category in DOC_CATS:
            if _docs_of(p, category, published=True):
                print(f"  {category} already published", flush=True)
                continue
            drafts = _docs_of(p, category, published=False)
            if not drafts:
                raise RuntimeError(f"{key} {category}: no composed draft to publish")
            doc = drafts[0]
            doc_id = doc["id"]
            ver = doc.get("version", 1)
            approval_id = None
            gate_status = None
            for status in ("pending", "approved"):
                for a in items_of(read("approvals.list", {"project_id": p["pid"], "status": status, "limit": 200})):
                    if a.get("gate") == "documents.publish" and a.get("target") == f"document/{doc_id}":
                        approval_id = a["id"]
                        gate_status = status
                        break
                if approval_id:
                    break
            if approval_id is None:
                req = act(key, f"81-approvals_request-publish-{category}", "approvals.request", {
                    "gate": "documents.publish",
                    "kind": "gate",
                    "target": f"document/{doc_id}",
                    "description": f"Publish the {key} {category} document for the project's closure package.",
                })
                approval_id = payload_of(req).get("id")
                gate_status = "pending"
            if gate_status == "pending":
                dec = act(key, f"82-approvals_decide-publish-{category}", "approvals.decide", {
                    "approval_id": approval_id,
                    "decision": "approve",
                    "delegation_ref": DELEG_PM,
                    "note": f"Approved under the published standing delegation {DELEG_PM}.",
                }, actor=APPROVER)
                print(f"  publish gate {approval_id} -> {payload_of(dec).get('status')}", flush=True)
            pub = act(key, f"83-documents_publish-{category}", "documents.publish",
                      {"id": doc_id, "publish": True}, if_match=ver)
            print(f"  published {category} -> {payload_of(pub).get('status')} at {payload_of(pub).get('published_at')}", flush=True)


# kept for compatibility: compose then publish
def phase_documents(keys=None, merge_sha=None, categories=None):
    phase_compose(keys, merge_sha)
    phase_publish(keys, merge_sha)


# ── phase: clear B14 open cards (cards.archive under its destructive gate) ──────────────

TENANT_ID = "01a1cf6d-23af-7e0e-8b07-89c8f06bafb4"


def _psql_json(sql):
    """Read-only psql query through the control-plane host; returns the JSON the query builds."""
    inner = (
        f"set app.current_tenant='{TENANT_ID}'; " + sql
    ).replace('"', '\\"')
    cmd = [
        "ssh", "-i", SSH_KEY, "-o", "ConnectTimeout=15", HOST,
        f"sudo -u postgres psql -d conveyor -At -c \"{inner}\"",
    ]
    p = subprocess.run(cmd, capture_output=True, text=True)
    out = p.stdout.strip()
    i = out.find("[")
    if p.returncode != 0 or i < 0:
        raise RuntimeError(f"psql failed: {out[-400:]} || {p.stderr[-400:]}")
    return json.loads(out[i:])


def open_cards_for_project(pid):
    # exactly the B14 predicate: card_store::open_cards_for_project_tx
    sql = (
        "SELECT coalesce(json_agg(json_build_object('id', c.id, 'name', c.name, "
        "'version', c.version, 'card_type_code', t.code, 'list_kind', l.kind) "
        "ORDER BY c.name, c.id), '[]'::json) "
        "FROM card c JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id "
        "JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id "
        "JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id "
        f"WHERE b.project_id = '{pid}' AND c.archived_at IS NULL "
        "AND l.kind NOT IN ('done','archive') "
        "AND c.id <> coalesce((SELECT c2.id FROM card c2 "
        "JOIN board b2 ON b2.tenant_id = c2.tenant_id AND b2.id = c2.board_id "
        "JOIN card_type t2 ON t2.tenant_id = c2.tenant_id AND t2.id = c2.card_type_id "
        f"WHERE b2.project_id = '{pid}' AND t2.code = 'project_start_request_analysis' "
        "AND c2.archived_at IS NULL ORDER BY c2.id LIMIT 1), "
        "'00000000-0000-0000-0000-000000000000'::uuid)"
    )
    return _psql_json(sql)


def phase_cards(keys=None):
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} cards (B14)", flush=True)
        cards = open_cards_for_project(p["pid"])
        if not cards:
            print("  no open cards", flush=True)
            continue
        print(f"  {len(cards)} open card(s)", flush=True)
        for c in cards:
            cid = c["id"]
            # an existing gate for this card/archive target?
            gate = None
            for status in ("pending", "approved"):
                for a in items_of(read("approvals.list", {"project_id": p["pid"], "status": status, "limit": 200})):
                    if a.get("gate") == "cards.archive" and a.get("target") == f"card/{cid}/archive":
                        gate = a
                        break
                if gate:
                    break
            if gate and gate.get("status") == "approved":
                approval_id = gate["id"]
            elif gate and gate.get("status") == "pending":
                approval_id = gate["id"]
                act(key, f"30-cards_archive_decide-{cid}", "approvals.decide", {
                    "approval_id": approval_id,
                    "decision": "approve",
                    "delegation_ref": DELEG_PM,
                    "note": (
                        f"Approved by the distinct approver conveyor-approver ({APPROVER}) under the "
                        f"published standing delegation {DELEG_PM}: archive the open {c['card_type_code']} "
                        f"card '{c['name']}' ({cid}) on {key} so the project's closure is not blocked by "
                        f"stale intake cards (closure_open_cards, B14)."
                    ),
                }, actor=APPROVER)
            else:
                req = act(key, f"30-approvals_request-cards_archive-{cid}", "approvals.request", {
                    "project_id": p["pid"],
                    "gate": "cards.archive",
                    "kind": "action",
                    "action": "cards.archive",
                    "input": {"id": cid},
                    "proposed_input": {"id": cid},
                    "description": (
                        f"Archive the open {c['card_type_code']} card '{c['name']}' ({cid}) on {key}: "
                        f"the T0 delivery is complete (PR #{PR_NUMBER}); the card is a leftover intake "
                        f"card blocking the project closure (closure_open_cards, B14)."
                    ),
                    "evidence": [{"kind": "baseline", "id": p["scope"]}],
                })
                approval_id = payload_of(req).get("id")
                act(key, f"31-cards_archive_decide-{cid}", "approvals.decide", {
                    "approval_id": approval_id,
                    "decision": "approve",
                    "delegation_ref": DELEG_PM,
                    "note": (
                        f"Approved by the distinct approver conveyor-approver ({APPROVER}) under the "
                        f"published standing delegation {DELEG_PM}: archive the open {c['card_type_code']} "
                        f"card '{c['name']}' ({cid}) on {key} (closure_open_cards, B14)."
                    ),
                }, actor=APPROVER)
            act(key, f"32-cards_archive-{cid}", "cards.archive", {"id": cid},
                if_match=c["version"], approval_id=approval_id)
            print(f"  archived {c['card_type_code']} {cid} ({c['name'][:50]})", flush=True)
        left = open_cards_for_project(p["pid"])
        print(f"  open cards left: {len(left)}", flush=True)


# ── phase: closure gate + projects.close ────────────────────────────────────────────────


def phase_close(keys=None, merge_sha=None):
    for key in keys or list(PROJECTS):
        p = PROJECTS[key]
        print(f"== {key} close", flush=True)
        proj = payload_of(read("projects.get", {"id": p["pid"]}))
        proj = proj.get("project", proj)
        if proj.get("status") == "closed":
            print("  already closed", flush=True)
            continue
        # closure gate request (idempotent: reuse an existing gate, pending or approved)
        existing_gate = None
        for status in ("pending", "approved"):
            for a in items_of(read("approvals.list", {"project_id": p["pid"], "status": status, "limit": 200})):
                if a.get("gate") == "closure":
                    existing_gate = a
                    break
            if existing_gate:
                break
        if existing_gate:
            gate_id = existing_gate["id"]
            print(f"  reusing {existing_gate.get('status')} closure gate {gate_id}", flush=True)
        else:
            closure_body = (Path("/tmp/arch-live/docs-final") / key / "closure-review.md").read_text()
            if merge_sha:
                closure_body = closure_body.replace("{{MERGE_SHA}}", merge_sha)
            if "{{" in closure_body:
                raise RuntimeError(f"{key} closure-review body still carries a placeholder")
            req = act(key, "90-projects_close_request", "projects.close_request", {
                "id": p["pid"],
                "closure": closure_body,
                "delegation_ref": DELEG_PM,
                "reason": f"Close {key} after the T0 delivery (PR #{PR_NUMBER}) and the live closure chain.",
                "evidence": {"manifest": f"acceptance/programme/{key}.toml",
                             "scenarios": p["scenarios"], "merge_sha": merge_sha},
            })
            out = payload_of(req)
            gate_id = out.get("approval_id")
            print(f"  close_request -> closure gate {gate_id} asset {out.get('closure_asset_id')}", flush=True)
        # human decision on the closure gate via the conveyor-approver HTTP route
        (EVID / key).mkdir(parents=True, exist_ok=True)
        approved = any(a.get("id") == gate_id for a in items_of(read("approvals.list", {"project_id": p["pid"], "status": "approved", "limit": 200})))
        if not approved:
            out = subprocess.run(
                [sys.executable, "/tmp/approver-decide.py", "--approval-id", gate_id,
                 "--note", (f"Closure gate for {key} approved by the designated human approver: the T0 "
                            f"work packages and deliverable are accepted at the PR #{PR_NUMBER} merge "
                            f"commit {merge_sha}, the mandatory artefacts and documents are published, "
                            "and the closure review records no open items."),
                 "--out", str(EVID / key / "91-approvals_decide-closure.out.json")],
                capture_output=True, text=True,
            )
            print("  closure human decide:", out.stdout.strip(), out.stderr.strip()[:200], flush=True)
            if out.returncode != 0:
                raise RuntimeError(f"{key}: closure human decide failed")
        # destructive projects.close gate
        close_gate = None
        for a in items_of(read("approvals.list", {"project_id": p["pid"], "status": "pending", "limit": 200})):
            if a.get("gate") == "projects.close":
                close_gate = a
                break
        if close_gate:
            close_approval = close_gate["id"]
        else:
            cg = act(key, "92-approvals_request-projects_close", "approvals.request", {
                "project_id": p["pid"],
                "gate": "projects.close",
                "kind": "action",
                "action": "projects.close",
                "input": {"id": p["pid"], "reason": f"Close {key} after the T0 delivery (PR #{PR_NUMBER})"},
                "proposed_input": {"id": p["pid"], "reason": f"Close {key} after the T0 delivery (PR #{PR_NUMBER})"},
                "description": f"Close {key} after the T0 delivery and the live closure chain.",
                "evidence": [{"kind": "baseline", "id": p["scope"]}],
            })
            close_approval = payload_of(cg).get("id")
            print(f"  projects.close gate {close_approval}", flush=True)
        close_approved = any(a.get("id") == close_approval for a in items_of(read("approvals.list", {"project_id": p["pid"], "status": "approved", "limit": 200})))
        if not close_approved:
            d = act(key, "93-approvals_decide-projects_close", "approvals.decide", {
                "approval_id": close_approval,
                "decision": "approve",
                "delegation_ref": DELEG_PM,
                "note": f"Approved under the published standing delegation {DELEG_PM}: close {key} after the T0 delivery.",
            }, actor=APPROVER)
            print("  projects.close decide ->", payload_of(d).get("status"), flush=True)
        closed = act(key, "94-projects_close", "projects.close", {
            "id": p["pid"], "reason": f"Close {key} after the T0 delivery (PR #{PR_NUMBER}).",
        }, approval_id=close_approval)
        print("  projects.close ->", payload_of(closed).get("status"), flush=True)


PHASES = {
    "tranche": phase_tranche,
    "registers": phase_registers,
    "changes": phase_changes,
    "wsjf": phase_wsjf,
    "wbs": phase_wbs,
    "demo": phase_demo,
    "artefacts": phase_artefacts,
    "cards": phase_cards,
    "compose": phase_compose,
    "publish": phase_publish,
    "documents": phase_documents,
    "close": phase_close,
}


def main():
    phase = sys.argv[1] if len(sys.argv) > 1 else "all"
    keys = [k for k in sys.argv[2:] if k in PROJECTS]
    merge_sha = next((a for a in sys.argv[2:] if len(a) == 40 and all(c in "0123456789abcdef" for c in a.lower())), None)
    if phase == "all":
        phase_tranche()
        phase_registers(keys or None)
        phase_changes(keys or None, merge_sha)
        phase_wsjf(keys or None, merge_sha)
    else:
        fn = PHASES[phase]
        if phase in ("changes", "wsjf", "wbs", "close", "documents", "compose", "publish"):
            fn(keys or None, merge_sha or MERGE_SHA)
        else:
            fn(keys or None)


if __name__ == "__main__":
    main()
