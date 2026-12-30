"""Shared helpers for kata D13 live closure acts.

Operator path: `ssh "$CONVEYOR_HOST"` (key `CONVEYOR_SSH_KEY`) -> `kubectl -n conveyor exec -i
deploy/conveyor-worker -- conveyor admin action invoke --tenant kata`. The host and key are
supplied by the environment and never committed. Evidence goes under `$KATA_WORK_DIR/acts`
(default `/tmp/kata-d13/acts`), state under `$KATA_WORK_DIR/STATE.json`. The approver tool is
the durable `scripts/decide-gates.py` in this repository (single-gate `--approval-id` mode).
"""
import json, os, pathlib, subprocess, sys

HOST = os.environ.get("CONVEYOR_HOST", "")
SSH_KEY = os.environ.get("CONVEYOR_SSH_KEY", "")
TENANT = "kata"
TENANT_ID = "01a226dd-1566-7571-afa7-70619160be27"
PROGRAMME = "01a232e3-e2eb-7002-9473-e214f2553eee"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"  # conveyor-approver (human, admin member)
DEFAULT_ACTOR = "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e"  # CLI default service actor
REPO = pathlib.Path(__file__).resolve().parents[3]
WORK = pathlib.Path(os.environ.get("KATA_WORK_DIR", "/tmp/kata-d13"))
EVID = pathlib.Path(os.environ.get("KATA_EVID", str(WORK / "acts")))
APPROVER_TOOL = pathlib.Path(
    os.environ.get("CONVEYOR_APPROVER_TOOL", str(REPO / "scripts" / "decide-gates.py"))
)
SNAPSHOT_SHA = "8098254717528539a201b79e0de1bae95d448602"
DEPLOY = "deploy/conveyor-worker"


def _require_operator():
    if not SSH_KEY or not HOST:
        raise RuntimeError(
            "CONVEYOR_SSH_KEY and CONVEYOR_HOST must be set for the operator path"
        )


def _ssh(action, payload, actor=None, if_match=None, approval_id=None):
    _require_operator()
    cmd = ["ssh", "-i", SSH_KEY, "-o", "ConnectTimeout=15", HOST,
           f"sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i {DEPLOY} -- "
           f"conveyor admin action invoke --tenant {TENANT} --name {action} --input /dev/stdin"]
    if actor: cmd += ["--actor-id", actor]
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

def act(key, label, action, payload, *, actor=None, if_match=None, approval_id=None, required=True):
    wire = {"input": payload} if (action == "approvals.request" and isinstance(payload, dict) and "input" in payload) else payload
    d = EVID / key
    d.mkdir(parents=True, exist_ok=True)
    (d / f"{label}.input.json").write_text(json.dumps(payload, indent=1, sort_keys=True) + "\n")
    out, err = _ssh(action, wire, actor=actor, if_match=if_match, approval_id=approval_id)
    (d / f"{label}.out.txt").write_text((json.dumps(out, indent=1, sort_keys=True) if out is not None else "") + "\n---ERR---\n" + err + "\n")
    if out is None:
        if err == "": return None
        if required: raise RuntimeError(f"{key} {label} {action} failed: {err}")
        print(f"  {label} {action}: refused: {err[:300]}", flush=True)
        return None
    return out

_token = None
import threading as _threading
_tok_lock = _threading.Lock()
_mod = None

def _approver_mod():
    global _mod
    if _mod is None:
        import importlib.util
        spec = importlib.util.spec_from_file_location("decide_gates", APPROVER_TOOL)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        _mod = mod
    return _mod

def pre_mint():
    with _tok_lock:
        global _token
        if _token is None:
            _token = _approver_mod().mint_token(SSH_KEY, HOST)
    return _token

def _refresh_token():
    global _token
    with _tok_lock:
        _token = None
        _token = _approver_mod().mint_token(SSH_KEY, HOST)
    return _token

def _is_approved(approval_id):
    try:
        items = items_of(read("approvals.list", {"status": "approved", "limit": 200}))
        return any(str(a.get("id")) == str(approval_id) for a in items)
    except Exception:
        return False

def decide_human(approval_id, note, out_path=None):
    """Human approvals.decide through the conveyor-approver user token (no delegation_ref).
    Mints the token once per process, refreshes it on HTTP 401, retries transient 5xx/429/transport."""
    global _token
    import time as _time
    mod = _approver_mod()
    status, resp = None, None
    for attempt in range(6):
        if _token is None:
            pre_mint()
        try:
            status, resp = mod.decide_with_token(_token, TENANT, str(approval_id), note)
        except Exception as e:
            status, resp = 0, {"detail": f"exception: {e}"}
        if status == 401:
            print("  token expired (401); refreshing", flush=True)
            _refresh_token()
            continue
        if status in (200, 201):
            break
        if status == 409 and _is_approved(approval_id):
            print(f"  gate {approval_id} already approved (409 on repeat)", flush=True)
            status = 200
            resp = {"already_approved": True}
            break
        if status in (0, 429, 500, 502, 503, 504) and attempt < 5:
            _time.sleep(1.0 * (2 ** attempt))
            print(f"  decide {approval_id} transient HTTP {status}; retry", flush=True)
            continue
        break
    out = json.dumps({"http_status": status, "body": resp}, indent=2)
    if out_path:
        p = pathlib.Path(out_path); p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(out + "\n")
    print(f"  human decide {approval_id}: HTTP {status}", flush=True)
    if status not in (200, 201):
        raise RuntimeError(f"approval_decide {approval_id} failed HTTP {status}: {out[-600:]}")
    return resp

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
