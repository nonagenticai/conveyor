"""Shared helpers for kata D13 live closure acts.

Operator path: `ssh "$CONVEYOR_HOST"` (key `CONVEYOR_SSH_KEY`) -> `kubectl -n conveyor exec -i
deploy/conveyor-worker -- conveyor admin action invoke --tenant kata`. The host and key are
supplied by the environment and never committed. Evidence goes under `$KATA_WORK_DIR/acts`
(default `/tmp/kata-d13/acts`), state under `$KATA_WORK_DIR/STATE.json`.

This helper decides nothing. The run that opens a gate must not also decide it, so `act` refuses
the decision actions and has no way to act as another account, and `require_approved` only reads.
The version that ran on 2026-12-29 did decide its own gates; see README.md.
"""
import json, os, pathlib, subprocess, sys

HOST = os.environ.get("CONVEYOR_HOST", "")
SSH_KEY = os.environ.get("CONVEYOR_SSH_KEY", "")
TENANT = "kata"
TENANT_ID = "01a226dd-1566-7571-afa7-70619160be27"
PROGRAMME = "01a232e3-e2eb-7002-9473-e214f2553eee"
REPO = pathlib.Path(__file__).resolve().parents[3]
WORK = pathlib.Path(os.environ.get("KATA_WORK_DIR", "/tmp/kata-d13"))
EVID = pathlib.Path(os.environ.get("KATA_EVID", str(WORK / "acts")))
APPROVER_TOOL = pathlib.Path(
    os.environ.get("CONVEYOR_APPROVER_TOOL", str(REPO / "scripts" / "decide-gates.py"))
)
SNAPSHOT_SHA = "8098254717528539a201b79e0de1bae95d448602"
DEPLOY = "deploy/conveyor-worker"
# Acts that decide something. They belong to someone other than the run that asked for them.
DECISION_ACTIONS = frozenset({
    "approvals.decide", "architecture.board_decide", "architecture.board_sit_decide",
    "architecture.contracts_approve", "architecture.reviews_record", "architecture.reviews_waive",
    "programmes.baseline_approve",
})

OWNER_ONLY_GATES = ("closure", "projects.close", "tranches.review")
# The account AI agents decide through. Its decisions never count as the owner's, also not when the
# server recorded them as `human`.
AGENT_APPROVER = "conveyor-approver"
AGENT_APPROVER_ID = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"


class NeedsDecision(RuntimeError):
    """The run stops here: someone else has to decide before it can go on."""


def _require_operator():
    if not SSH_KEY or not HOST:
        raise RuntimeError(
            "CONVEYOR_SSH_KEY and CONVEYOR_HOST must be set for the operator path"
        )


def _ssh(action, payload, if_match=None, approval_id=None):
    if action in DECISION_ACTIONS:
        raise NeedsDecision(f"{action} is a decision; this run may not make it")
    _require_operator()
    cmd = ["ssh", "-i", SSH_KEY, "-o", "ConnectTimeout=15", HOST,
           f"sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i {DEPLOY} -- "
           f"conveyor admin action invoke --tenant {TENANT} --name {action} --input /dev/stdin"]
    if if_match is not None: cmd += ["--if-match", str(if_match)]
    if approval_id: cmd += ["--approval-id", str(approval_id)]
    p = subprocess.run(cmd, input=json.dumps(payload), capture_output=True, text=True)
    out = p.stdout
    if p.returncode == 0 and out.strip() == "null":
        return None, ""
    i = out.find("{")
    if p.returncode != 0 or i < 0:
        return None, (p.stdout[-800:] + " || " + p.stderr[-800:]).strip()
    try:
        return json.loads(out[i:]), ""
    except json.JSONDecodeError as e:
        return None, f"bad json: {e}: {out[i:i+300]}"

def payload_of(d):
    if isinstance(d, dict) and isinstance(d.get("output"), dict):
        return d["output"]
    if isinstance(d, dict) and isinstance(d.get("output"), list):
        return d["output"]
    return d if d is not None else {}

def items_of(d):
    if d is None: return []
    o = payload_of(d)
    if isinstance(o, dict):
        return o.get("items") or o.get("rows") or []
    if isinstance(o, list): return o
    return []

def read(name, payload):
    d, err = _ssh(name, payload)
    if d is None:
        raise RuntimeError(f"read {name} failed: {err}")
    return d

def act(key, label, action, payload, *, if_match=None, approval_id=None, required=True):
    wire = {"input": payload} if (action == "approvals.request" and isinstance(payload, dict) and "input" in payload) else payload
    d = EVID / key
    d.mkdir(parents=True, exist_ok=True)
    (d / f"{label}.input.json").write_text(json.dumps(payload, indent=1, sort_keys=True) + "\n")
    out, err = _ssh(action, wire, if_match=if_match, approval_id=approval_id)
    (d / f"{label}.out.txt").write_text((json.dumps(out, indent=1, sort_keys=True) if out is not None else "") + "\n---ERR---\n" + err + "\n")
    if out is None:
        if err == "": return None
        if required: raise RuntimeError(f"{key} {label} {action} failed: {err}")
        print(f"  {label} {action}: refused: {err[:300]}", flush=True)
        return None
    return out

def approvals(status=None, project_id=None):
    """Every matching gate, across all pages."""
    rows, cursor = [], None
    for _ in range(50):
        payload = {"limit": 200}
        if status: payload["status"] = status
        if project_id: payload["project_id"] = project_id
        if cursor: payload["cursor"] = cursor
        page = payload_of(read("approvals.list", payload))
        rows += page.get("items") or []
        cursor = page.get("next_cursor")
        if not cursor:
            return rows
    raise RuntimeError("approvals.list did not finish within 50 pages")

def person_approved(gate):
    """Whether a person other than the agents' approver account approved this gate."""
    return gate.get("status") == "approved" and any(
        d.get("decision") == "approve" and d.get("decided_by_kind") == "human"
        and d.get("approver_id") and d["approver_id"] != AGENT_APPROVER_ID
        and d.get("approver") != AGENT_APPROVER
        for d in gate.get("decisions") or [])

def require_approved(approval_id):
    """Return the gate if someone else has approved it; otherwise stop. Never posts a decision."""
    gate = next((a for a in approvals() if str(a.get("id")) == str(approval_id)), None)
    if gate is None:
        raise RuntimeError(f"gate {approval_id} is not in approvals.list")
    if gate.get("status") != "approved" and gate.get("gate") in OWNER_ONLY_GATES:
        raise NeedsDecision(
            f"gate {approval_id} ({gate['gate']}) is {gate.get('status')}: the owner decides every "
            "closure personally. Run this stage again after that.")
    if gate.get("gate") in OWNER_ONLY_GATES and not person_approved(gate):
        raise NeedsDecision(
            f"gate {approval_id} ({gate['gate']}) is approved, but not by a person other than "
            f"{AGENT_APPROVER}: the owner decides every closure personally.")
    if gate.get("status") != "approved":
        raise NeedsDecision(
            f"gate {approval_id} ({gate.get('gate')}, target {gate.get('target')}) is {gate.get('status')}. "
            "This run does not decide gates. Have it decided independently (a person in the product; "
            f"for a documents.publish gate also {APPROVER_TOOL.name}, driven by a different agent), "
            "then run this stage again.")
    by = ", ".join(f"{d.get('approver')} as {d.get('decided_by_kind')}" for d in gate.get("decisions") or [])
    print(f"  gate {approval_id} was approved by {by or 'an unrecorded approver'}, not by this run", flush=True)
    return gate

def psql(sql):
    _require_operator()
    inner = f"set app.current_tenant='{TENANT_ID}'; {sql}"
    cmd = ["ssh", "-i", SSH_KEY, "-o", "ConnectTimeout=15", HOST,
           f"sudo -u postgres psql -d conveyor -At -c \"{inner}\""]
    p = subprocess.run(cmd, capture_output=True, text=True)
    if p.returncode != 0:
        raise RuntimeError(p.stderr[-800:])
    out = p.stdout.strip()
    lines = out.splitlines()
    while lines and lines[0].strip() in ("SET", "BEGIN", "COMMIT", "SELECT 1"):
        lines = lines[1:]
    out = "\n".join(lines).strip()
    for ch in ("[", "{"):
        i = out.find(ch)
        if i >= 0:
            return out[i:]
    return out
