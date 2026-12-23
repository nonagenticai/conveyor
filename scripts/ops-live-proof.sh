#!/usr/bin/env bash
# The P1.4 live proof: an injected pod failure in the tenant ops namespace, mitigated by an
# approved destructive write, resolved with a linked postmortem (conveyor#78 P1.4, conveyor#8 P7).
#
# The deployed service has no documented headless bearer token, so the operator CLI is the
# supported write path (skill `conveyor-api`). Every step is one action through the real engine;
# nothing here writes SQL.
#
# The mitigation is DESTRUCTIVE and its approval is a HUMAN decision: this script requests the
# gate and stops. A person decides it in the console (or with `approvals.decide` under their own
# identity — never the service actor that requested it), then `continue` resumes the lifecycle.
#
# Usage:
#   scripts/ops-live-proof.sh inject    # crash-looping Deployment into the tenant ops namespace
#   scripts/ops-live-proof.sh open      # ops.incident on the programme board
#   scripts/ops-live-proof.sh triage     # ops.triage with the published crash-loop runbook
#   scripts/ops-live-proof.sh request    # approvals.request for the restart (prints the id)
#   scripts/ops-live-proof.sh wait       # poll until the approval is decided
#   scripts/ops-live-proof.sh mitigate   # ops.mitigate under the approved gate
#   scripts/ops-live-proof.sh resolve     # ops.postmortem + ops.resolve
#   scripts/ops-live-proof.sh assert      # read the card meta back
#   scripts/ops-live-proof.sh cleanup     # delete the fixture Deployment
#
#   scripts/ops-live-proof.sh --claim architecture-reads  # ART.17, read-only
#   scripts/ops-live-proof.sh --claim pf1                 # ART.14, read-only end state; the
#                                                         # recorded board approval is asserted
#   scripts/ops-live-proof.sh --claim phase-advance       # ART.13, read-only end state; the
#                                                         # recorded advance/close/archive is asserted
#   scripts/ops-live-proof.sh --self-test                 # fixtures: PASS, NEEDS-LIVE-only, refusal
#
# A `--claim` run only invokes read actions (`read_action` below is the only invoke path) and
# fetches the live snapshot. It writes nothing: each claim re-reads the live end state and asserts
# the values the canonical receipt in docs/evidence/t9-live/ records. A receipt that carries only
# a NEEDS-LIVE marker is a FAIL, never a pass. Exit 0 only when every printed line is PASS.
#
# State (ids) is kept in a state file so the steps can run in separate invocations around the
# human decision.
set -uo pipefail

TENANT=${TENANT:-nonagentic}
NAMESPACE=${NAMESPACE:-nonagentic-ops}
DEPLOYMENT=${DEPLOYMENT:-ops-proof}
STATE=${STATE:-/tmp/ops-live-proof.state}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
EVIDENCE_DIR=${EVIDENCE_DIR:-$ROOT/docs/evidence/t9-live}
SNAPSHOT_URL=${SNAPSHOT_URL:-https://conveyor.nonagentic.ai/design/data/snapshot.js}
SNAPSHOT_TIMEOUT=${SNAPSHOT_TIMEOUT:-120}
# The host and key are the operator's, from the environment — never committed (the public repo
# refuses internal hostnames and tailnet addresses; the same values live in the conveyor-api skill).
# They are required only by a command that reaches the live service, so --self-test runs offline.
: "${CONVEYOR_SSH_KEY:=}"
: "${CONVEYOR_HOST:=}"
CONVEYOR_NAMESPACE=${CONVEYOR_NAMESPACE:-conveyor}
# The ops writes need the service-account token; the serve container mounts none and the
# worker container does (measured 2026-12-15: `ops.k8s_restart` 503 on serve, success in worker).
CONVEYOR_DEPLOY=${CONVEYOR_DEPLOY:-deploy/conveyor-worker}
# Optional operator override: a local conveyor binary (with the live DB environment already
# loaded) instead of the pod's admin CLI. Kubectl inject/cleanup still go through SSH.
CONVEYOR_LOCAL_BIN=${CONVEYOR_LOCAL_BIN:-}
KUBECTL_SSH=(ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST")
KUBECTL=(sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl)

require_transport() {
  [ -n "${CONVEYOR_SSH_KEY:-}" ] || die "CONVEYOR_SSH_KEY is unset (the operator key; see the conveyor-api skill)"
  [ -n "${CONVEYOR_HOST:-}" ] || die "CONVEYOR_HOST is unset (user@host; see the conveyor-api skill)"
}

say() { printf '%s\n' "$*"; }
die() { say "FAILED: $*" >&2; exit 1; }
load_state() { [ -f "$STATE" ] && . "$STATE" || true; }
save() { printf '%s=%q\n' "$1" "$2" >> "$STATE"; }
kube() { "${KUBECTL_SSH[@]}" "${KUBECTL[*]} $*"; }

# One action through the operator transport (the documented headless path).
#
# The `conveyor-ctl` shim the script used to call lived in the `conveyor-api` skill, which is no
# longer installed on this box; the capability is the pod's own admin CLI. The old shim unwrapped
# a top-level `input` member, so documents in that shape are accepted here too — the action
# receives the inner document, and a document without the wrapper is passed through unchanged.
ctl() { # action [document] — the document defaults to stdin
  local action="$1" doc="${2:-}" input
  if [ -z "$doc" ]; then
    doc=$(cat)
  fi
  input=$(printf '%s' "$doc" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(json.dumps({"input": d.get("input", d)}))')
  if [ -n "$CONVEYOR_LOCAL_BIN" ]; then
    "$CONVEYOR_LOCAL_BIN" admin action invoke --tenant "$TENANT" --name "$action" --input /dev/stdin <<<"$input"
    return $?
  fi
  "${KUBECTL_SSH[@]}" \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n ${CONVEYOR_NAMESPACE:-conveyor} exec -i ${CONVEYOR_DEPLOY:-deploy/conveyor} -- conveyor admin action invoke --tenant $TENANT --name $action --input /dev/stdin" \
    <<<"$input"
}

# A destructive invoke, with the approved gate named on the CALL (the wrapper has no flag for
# it, so this is the raw documented form).
invoke_gated() {
  local action="$1" approval="$2" input="$3"
  local wrapped
  wrapped=$(printf '%s' "$input" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(json.dumps({"input": d}))')
  if [ -n "$CONVEYOR_LOCAL_BIN" ]; then
    "$CONVEYOR_LOCAL_BIN" admin action invoke --tenant "$TENANT" --name "$action" \
      --input /dev/stdin --approval-id "$approval" <<<"$wrapped"
    return $?
  fi
  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "${CONVEYOR_NAMESPACE:-conveyor}" \
    exec -i "${CONVEYOR_DEPLOY:-deploy/conveyor}" -- \
    conveyor admin action invoke --tenant "$TENANT" --name "$action" \
    --input /dev/stdin --approval-id "$approval" <<<"$wrapped"
}

# The board/list: the T9 architecture project's board carries the programme's operational cards.
board() {
  if [ -z "${BOARD_ID:-}" ]; then
    die "BOARD_ID is unset (export BOARD_ID=<uuid> LIST_ID=<uuid> RUNBOOK_ID=<uuid>)"
  fi
}

# --------------------------------------------------------------------------- --claim (ART.13/14/17)
#
# The claim mode is READ-ONLY. `read_action` is the only invocation path here and its callers are
# fixed read actions; a write leg is printed NEEDS-LIVE instead. The claims and their canonical
# receipts are indexed in docs/evidence/t9-live/README.md.

read_action() { # name input out-file — a read-only action through the operator transport
  local name="$1" input="$2" out="$3"
  require_transport
  printf '%s' "$input" | "${KUBECTL_SSH[@]}" \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n $CONVEYOR_NAMESPACE exec -i $CONVEYOR_DEPLOY -- conveyor admin action invoke --tenant $TENANT --name $name --input /dev/stdin" \
    >"$out" 2>"$out.err"
}

invoke_shape() {
  printf 'ssh -i %s %s sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n %s exec -i %s -- conveyor admin action invoke' \
    "$CONVEYOR_SSH_KEY" "$CONVEYOR_HOST" "$CONVEYOR_NAMESPACE" "$CONVEYOR_DEPLOY"
}

fetch_snapshot() { # out-file — the published live snapshot (read-only)
  local out="$1"
  if [ -n "${SNAPSHOT_FILE:-}" ] && [ -f "$SNAPSHOT_FILE" ]; then
    cp "$SNAPSHOT_FILE" "$out" 2>"$out.err"
    return $?
  fi
  curl -fsS --max-time "$SNAPSHOT_TIMEOUT" "$SNAPSHOT_URL" -o "$out" 2>"$out.err"
}

claim_supported() {
  case "$1" in architecture-reads|pf1|phase-advance) return 0;; *) return 1;; esac
}

claim_usage() {
  say "usage: $0 --claim {architecture-reads|pf1|phase-advance}" >&2
  say "  architecture-reads  ART.17 — the three read actions and the live snapshot section" >&2
  say "  pf1                 ART.14 — PF-1 superseded onto the published principles page" >&2
  say "  phase-advance       ART.13 — the recorded live phase advance's end state" >&2
}

judge_architecture_reads() { # profile skills maturity snapshot receipt
  python3 -I - "$@" <<'PY'
import json, sys

profile_p, skills_p, maturity_p, snapshot_p, receipt = sys.argv[1:6]
rows = []


def emit(status, name, detail=""):
    rows.append(status)
    print(f"{status:10} {name}" + (f": {detail}" if detail else ""))


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except Exception as error:  # noqa: BLE001 - the judge reports any unreadable fixture
        return error


profile = load(profile_p)
body = profile.get("profile") if isinstance(profile, dict) else None
if isinstance(body, dict) and body.get("id"):
    emit("PASS", "profile_get", f"{body.get('key', '?')} v{body.get('version', '?')}")
else:
    emit("FAIL", "profile_get", f"no profile.id in the action output: {str(profile)[:160]}")

for name, path in (("skills_list", skills_p), ("maturity_list", maturity_p)):
    document = load(path)
    items = document.get("items") if isinstance(document, dict) else None
    if isinstance(items, list) and items:
        emit("PASS", name, f"{len(items)} row(s)")
    else:
        emit("FAIL", name, f"no items in the action output: {str(document)[:160]}")


def parse_snapshot(path):
    with open(path, encoding="utf-8", errors="replace") as handle:
        text = handle.read()
    marker = text.find("window.")
    if marker != -1:
        equals = text.find("=", marker)
        if equals != -1:
            body = text[equals + 1:]
            end = body.rfind(";")
            if end != -1:
                body = body[:end]
            try:
                return json.loads(body.strip())
            except json.JSONDecodeError:
                pass
    start, stop = text.find("{"), text.rfind("}")
    if start == -1 or stop == -1:
        raise ValueError("no JSON object in the snapshot")
    return json.loads(text[start:stop + 1])


def find_architecture(document):
    if isinstance(document, dict):
        section = document.get("architecture")
        if isinstance(section, dict) and any(
            key in section for key in ("artifacts", "phase_progress", "profiles", "skills", "maturity")
        ):
            return section
        for value in document.values():
            found = find_architecture(value)
            if found is not None:
                return found
    elif isinstance(document, list):
        for value in document:
            found = find_architecture(value)
            if found is not None:
                return found
    return None


try:
    architecture = find_architecture(parse_snapshot(snapshot_p))
    if architecture is None:
        emit("FAIL", "live snapshot", "the snapshot carries no architecture section")
    else:
        keys = sorted(architecture)
        missing = [key for key in ("profiles", "skills", "maturity") if key not in architecture]
        if missing:
            emit("FAIL", "live snapshot", f"{len(keys)} architecture keys {keys}; missing {missing}")
        else:
            emit("PASS", "live snapshot", f"{len(keys)} architecture keys incl. profiles, skills, maturity")
except Exception as error:  # noqa: BLE001
    emit("FAIL", "live snapshot", f"unreadable: {error}")

print(f"CLAIM architecture-reads: {'PASS' if all(row == 'PASS' for row in rows) else 'NOT-PROVEN'} (receipt: {receipt})")
sys.exit(0 if all(row == "PASS" for row in rows) else 1)
PY
}

judge_pf1() { # search docs artifact receipt ssh-command tenant
  python3 -I - "$@" <<'PY'
import json, sys

search_p, docs_p, artifact_p, receipt, ssh_command, tenant = sys.argv[1:7]
rows = []
approved_gate = "01a26183-157d-7eab-8c25-e83e2fd48b4f"


def emit(status, name, detail=""):
    rows.append(status)
    print(f"{status:10} {name}" + (f": {detail}" if detail else ""))


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except Exception as error:  # noqa: BLE001
        return error


search = load(search_p)
items = search.get("items", []) if isinstance(search, dict) else []
candidates = [
    item for item in items
    if item.get("artifact_kind") == "principles_catalog"
    and item.get("superseded_by_id") is None
    and item.get("supersedes_id")
]
current = next((item for item in candidates if item.get("status") == "approved"), None)
if current is None:
    emit("FAIL", "pf1 supersede", "no approved principles-catalog artefact supersedes an older one")
    artifact = None
else:
    emit("PASS", "pf1 supersede", f"artifact {current.get('id')} supersedes {current.get('supersedes_id')}")
    artifact = current

document_id = (artifact or {}).get("document_id")
docs = load(docs_p)
published = docs.get("items", []) if isinstance(docs, dict) else []
document = next((item for item in published if item.get("id") == document_id), None)
if document is None:
    emit("FAIL", "published principles page", f"document {document_id} is not in the publishable architecture-principles list")
elif document.get("status") == "active" and document.get("publishable") is True:
    emit("PASS", "published principles page", f"document {document_id} ({document.get('title', '?')})")
else:
    emit("FAIL", "published principles page", f"document {document_id} is {document.get('status')} publishable={document.get('publishable')}")

read_back = load(artifact_p)
if not isinstance(read_back, dict) or not read_back.get("id"):
    emit("FAIL", "artifacts_get", f"no artefact read back: {str(read_back)[:160]}")
elif read_back.get("document_id") != document_id or read_back.get("status") != "approved":
    emit("FAIL", "artifacts_get", f"document_id={read_back.get('document_id')} status={read_back.get('status')}")
else:
    emit("PASS", "artifacts_get", f"{read_back.get('id')} approved, document_id matches")

recorded_approval = load(receipt)
approval = recorded_approval.get("approval") if isinstance(recorded_approval, dict) else None
if (
    isinstance(approval, dict)
    and approval.get("id") == approved_gate
    and approval.get("decided_actor")
    and isinstance(read_back, dict)
    and read_back.get("status") == "approved"
    and read_back.get("reviewed_at")
):
    emit(
        "PASS", "human board approval",
        f"recorded by {approval.get('decided_actor')} under gate {approval.get('id')}; "
        f"artefact {read_back.get('id')} approved at {read_back.get('reviewed_at')}",
    )
else:
    emit(
        "FAIL", "human board approval",
        f"the receipt records no approval under gate {approved_gate} beside an approved artefact: "
        f"{str(approval)[:160]}",
    )
print(f"CLAIM pf1: {'PASS' if all(row == 'PASS' for row in rows) else 'NOT-PROVEN'} (receipt: {receipt})")
sys.exit(0 if all(row == "PASS" for row in rows) else 1)
PY
}

judge_phase_advance() { # project receipt project-id ssh-command tenant
  python3 -I - "$@" <<'PY'
import json, sys

project_p, receipt_p, project_id, ssh_command, tenant = sys.argv[1:6]
rows = []


def emit(status, name, detail=""):
    rows.append(status)
    print(f"{status:10} {name}" + (f": {detail}" if detail else ""))


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except Exception as error:  # noqa: BLE001
        return error


def find_id(document, ident):
    if isinstance(document, dict):
        if document.get("id") == ident:
            return document
        for value in document.values():
            found = find_id(value, ident)
            if found is not None:
                return found
    elif isinstance(document, list):
        for value in document:
            found = find_id(value, ident)
            if found is not None:
                return found
    return None


document = load(project_p)
project = find_id(document, project_id)
if project is None:
    emit("FAIL", "phase-advance project", f"projects.get returned no row with id {project_id}: {str(document)[:160]}")
elif project.get("status") not in ("closed", "archived"):
    emit("FAIL", "phase-advance project", f"{project_id} is {project.get('status')}, not closed")
else:
    emit("PASS", "phase-advance project", f"{project_id} {project.get('status')} v{project.get('version')}")

receipt = load(receipt_p)
advance = receipt.get("advance", {}) if isinstance(receipt, dict) else {}
close = receipt.get("close", {}) if isinstance(receipt, dict) else {}
if (
    isinstance(receipt, dict)
    and receipt.get("mode") == "phase-advance"
    and advance.get("closed_phase") == "preliminary"
    and advance.get("next_phase") == "a"
    and close.get("decision") == "approve"
):
    emit("PASS", "phase-advance trace receipt", f"{receipt_p} records preliminary -> a under approval {close.get('approval_id')}")
else:
    emit("FAIL", "phase-advance trace receipt", f"{receipt_p} does not record an approved preliminary -> a advance")

archive = receipt.get("archive", {}) if isinstance(receipt, dict) else {}
artifact_ids = advance.get("artifact_ids") if isinstance(advance, dict) else None
if (
    isinstance(receipt, dict)
    and advance.get("closed_phase") == "preliminary"
    and advance.get("next_phase") == "a"
    and isinstance(artifact_ids, list) and artifact_ids
    and close.get("decision") == "approve"
    and close.get("approval_id")
    and archive.get("status") == "archived"
):
    emit(
        "PASS", "live phase advance",
        f"recorded preliminary -> a under approval {close.get('approval_id')}, "
        f"{len(artifact_ids)} artefact(s), archived v{archive.get('version')}",
    )
else:
    emit(
        "FAIL", "live phase advance",
        "the receipt records no approved preliminary -> a advance with its artefacts, close and archive",
    )
print(f"CLAIM phase-advance: {'PASS' if all(row == 'PASS' for row in rows) else 'NOT-PROVEN'} (receipt: {receipt_p})")
sys.exit(0 if all(row == "PASS" for row in rows) else 1)
PY
}

cmd_claim_architecture_reads() {
  local tmp; tmp=$(mktemp -d)
  say "== ART.17 architecture-reads (read-only): the three read actions and the live snapshot"
  read_action architecture.profile_get '{}' "$tmp/profile.json"
  read_action architecture.skills_list '{}' "$tmp/skills.json"
  read_action architecture.maturity_list '{}' "$tmp/maturity.json"
  if ! fetch_snapshot "$tmp/snapshot.js"; then
    say "FAIL       live snapshot: fetch failed: $(tr '\n' ' ' < "$tmp/snapshot.js.err" | head -c 200)"
  fi
  judge_architecture_reads "$tmp/profile.json" "$tmp/skills.json" "$tmp/maturity.json" \
    "$tmp/snapshot.js" "$EVIDENCE_DIR/architecture-reads-20261210T194140Z.json"
  local rc=$?
  rm -rf "$tmp"
  return "$rc"
}

cmd_claim_pf1() {
  local tmp; tmp=$(mktemp -d)
  say "== ART.14 pf1 (read-only): PF-1 superseded onto the published principles page"
  read_action architecture.repository_search '{"query":"PF-1"}' "$tmp/search.json"
  read_action documents.list '{"category":"architecture-principles","publishable":true}' "$tmp/docs.json"
  local artifact_id; artifact_id=$(python3 -I - "$tmp/search.json" <<'PY'
import json, sys
try:
    items = json.load(open(sys.argv[1], encoding="utf-8")).get("items", [])
except Exception:
    items = []
for item in items:
    if (
        item.get("artifact_kind") == "principles_catalog"
        and item.get("superseded_by_id") is None
        and item.get("supersedes_id")
        and item.get("status") == "approved"
    ):
        print(item.get("id", ""))
        break
PY
)
  if [ -n "$artifact_id" ]; then
    read_action architecture.artifacts_get "{\"id\":\"$artifact_id\"}" "$tmp/artifact.json"
  else
    : > "$tmp/artifact.json"
  fi
  judge_pf1 "$tmp/search.json" "$tmp/docs.json" "$tmp/artifact.json" \
    "$EVIDENCE_DIR/pf1-20261211T114712Z.json" "$(invoke_shape)" "$TENANT"
  local rc=$?
  rm -rf "$tmp"
  return "$rc"
}

cmd_claim_phase_advance() {
  local tmp; tmp=$(mktemp -d)
  local project_id=01a261bc-c5c6-7f96-a596-26dae0a56d1c
  say "== ART.13 phase-advance (read-only): the recorded live advance's end state"
  read_action projects.get "{\"id\":\"$project_id\"}" "$tmp/project.json"
  judge_phase_advance "$tmp/project.json" "$EVIDENCE_DIR/phase-advance-20261211T114712Z.json" \
    "$project_id" "$(invoke_shape)" "$TENANT"
  local rc=$?
  rm -rf "$tmp"
  return "$rc"
}

cmd_claim() {
  local claim="${1:-}"
  case "$claim" in
    architecture-reads) cmd_claim_architecture_reads;;
    pf1) cmd_claim_pf1;;
    phase-advance) cmd_claim_phase_advance;;
    "") claim_usage; return 2;;
    *) say "REFUSED: unknown claim '$claim'" >&2; claim_usage; return 2;;
  esac
}

cmd_self_test() {
  local tmp; tmp=$(mktemp -d); local fails=0
  pass() { say "PASS self-test: $*"; }
  fail() { say "FAIL self-test: $*"; fails=$((fails + 1)); }

  cat > "$tmp/profile.json" <<'JSON'
{"profile": {"id": "p1", "key": "conveyor-software-delivery", "version": 3}, "standard": []}
JSON
  cat > "$tmp/skills.json" <<'JSON'
{"items": [{"role": "programme architect", "categories": []}]}
JSON
  cat > "$tmp/maturity.json" <<'JSON'
{"items": [{"assessment_id": "a1", "dimensions": []}]}
JSON
  cat > "$tmp/snapshot.js" <<'JSON'
window.CONVEYOR_SNAPSHOT = {"architecture": {"profiles": {}, "skills": [], "maturity": [], "phase_progress": []}};
JSON
  cat > "$tmp/snapshot-missing.js" <<'JSON'
window.CONVEYOR_SNAPSHOT = {"projects": []};
JSON
  cat > "$tmp/search.json" <<'JSON'
{"items": [{"artifact_kind": "principles_catalog", "id": "new", "status": "approved", "supersedes_id": "old", "superseded_by_id": null, "document_id": "doc1"}]}
JSON
  cat > "$tmp/docs.json" <<'JSON'
{"items": [{"id": "doc1", "title": "Architecture principles", "status": "active", "publishable": true}]}
JSON
  cat > "$tmp/artifact.json" <<'JSON'
{"id": "new", "status": "approved", "document_id": "doc1", "reviewed_at": "2026-12-11T00:00:00Z", "reviewer_id": "board1"}
JSON
  cat > "$tmp/pf1-receipt.json" <<'JSON'
{"status": "ok", "mode": "pf1", "approval": {"decided_actor": "conveyor-approver", "id": "01a26183-157d-7eab-8c25-e83e2fd48b4f"}}
JSON
  cat > "$tmp/pf1-needs-live.json" <<'JSON'
{"status": "ok", "mode": "pf1", "needs_live": "human board approval NEEDS-LIVE"}
JSON
  cat > "$tmp/project.json" <<'JSON'
{"project": {"id": "proj1", "status": "closed", "version": 2, "archived": "archived v3"}}
JSON
  cat > "$tmp/receipt.json" <<'JSON'
{"status": "ok", "mode": "phase-advance", "advance": {"closed_phase": "preliminary", "next_phase": "a", "artifact_ids": ["a1", "a2", "a3"]}, "close": {"decision": "approve", "approval_id": "g1"}, "archive": {"status": "archived", "version": 3}}
JSON
  cat > "$tmp/receipt-needs-live.json" <<'JSON'
{"status": "ok", "mode": "phase-advance", "needs_live": "live phase advance NEEDS-LIVE"}
JSON

  judge_architecture_reads "$tmp/profile.json" "$tmp/skills.json" "$tmp/maturity.json" "$tmp/snapshot.js" receipt > "$tmp/ar-good"
  local rc=$?
  if [ "$rc" -eq 0 ] && grep -q '^PASS' "$tmp/ar-good" && grep -q 'CLAIM architecture-reads: PASS' "$tmp/ar-good"; then
    pass "architecture-reads: every assertion PASS, exit 0"
  else
    fail "architecture-reads PASS fixture (exit $rc): $(tr '\n' '|' < "$tmp/ar-good")"
  fi

  judge_architecture_reads "$tmp/profile.json" "$tmp/skills.json" "$tmp/maturity.json" "$tmp/snapshot-missing.js" receipt > "$tmp/ar-bad"
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q '^FAIL.*live snapshot' "$tmp/ar-bad"; then
    pass "architecture-reads: a snapshot with no architecture section FAILs"
  else
    fail "architecture-reads FAIL fixture (exit $rc)"
  fi

  judge_pf1 "$tmp/search.json" "$tmp/docs.json" "$tmp/artifact.json" "$tmp/pf1-receipt.json" "ssh-cmd" nonagentic > "$tmp/pf1-good"
  rc=$?
  if [ "$rc" -eq 0 ] && grep -q '^PASS.*pf1 supersede' "$tmp/pf1-good" && grep -q '^PASS.*human board approval' "$tmp/pf1-good" && grep -q 'CLAIM pf1: PASS' "$tmp/pf1-good"; then
    pass "pf1: supersession and recorded board approval PASS, exit 0"
  else
    fail "pf1 PASS fixture (exit $rc): $(tr '\n' '|' < "$tmp/pf1-good")"
  fi

  judge_pf1 "$tmp/search.json" "$tmp/docs.json" "$tmp/artifact.json" "$tmp/pf1-needs-live.json" "ssh-cmd" nonagentic > "$tmp/pf1-only" 2>&1
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q '^FAIL.*human board approval' "$tmp/pf1-only"; then
    pass "pf1: a NEEDS-LIVE-only receipt FAILs, exit 1"
  else
    fail "pf1 NEEDS-LIVE-only fixture (exit $rc)"
  fi

  judge_phase_advance "$tmp/project.json" "$tmp/receipt.json" proj1 "ssh-cmd" nonagentic > "$tmp/pa-good"
  rc=$?
  if [ "$rc" -eq 0 ] && grep -q '^PASS.*phase-advance project' "$tmp/pa-good" && grep -q '^PASS.*live phase advance' "$tmp/pa-good" && grep -q 'CLAIM phase-advance: PASS' "$tmp/pa-good"; then
    pass "phase-advance: recorded advance, close and archive PASS, exit 0"
  else
    fail "phase-advance PASS fixture (exit $rc): $(tr '\n' '|' < "$tmp/pa-good")"
  fi

  judge_phase_advance "$tmp/project.json" "$tmp/receipt-needs-live.json" proj1 "ssh-cmd" nonagentic > "$tmp/pa-only" 2>&1
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q '^FAIL.*live phase advance' "$tmp/pa-only"; then
    pass "phase-advance: a NEEDS-LIVE-only receipt FAILs, exit 1"
  else
    fail "phase-advance NEEDS-LIVE-only fixture (exit $rc)"
  fi

  if claim_supported architecture-reads && ! claim_supported duplicate-group; then
    pass "claim_supported: the three claims admitted, an unknown name refused"
  else
    fail "claim_supported allow-list"
  fi

  "$0" --claim bogus > "$tmp/refuse" 2>&1; rc=$?
  if [ "$rc" -eq 2 ] && grep -q 'REFUSED: unknown claim' "$tmp/refuse"; then
    pass "refusal: --claim bogus exits 2 naming the unknown claim"
  else
    fail "refusal: --claim bogus (exit $rc)"
  fi

  "$0" --claim > "$tmp/refuse-empty" 2>&1; rc=$?
  if [ "$rc" -eq 2 ] && grep -q 'usage:.*--claim' "$tmp/refuse-empty"; then
    pass "refusal: --claim with no name exits 2 with the usage"
  else
    fail "refusal: --claim with no name (exit $rc)"
  fi

  ( unset CONVEYOR_SSH_KEY CONVEYOR_HOST; require_transport ) > "$tmp/refuse-env" 2>&1; rc=$?
  if [ "$rc" -eq 1 ] && grep -q 'CONVEYOR_SSH_KEY is unset' "$tmp/refuse-env"; then
    pass "refusal: a live claim without the operator transport refuses"
  else
    fail "refusal: missing operator transport (exit $rc)"
  fi

  local writes; writes=$(grep -oE 'read_action +[a-z_.]+' "$0" | awk '{print $2}' | sort -u | grep -vE '^(architecture\.(profile_get|skills_list|maturity_list|repository_search|artifacts_get)|documents\.list|projects\.get)$' || true)
  if [ -z "$writes" ]; then
    pass "read-only: every invoke is on the read allow-list"
  else
    fail "read-only: non-read action(s) invoked: $writes"
  fi

  rm -rf "$tmp"
  if [ "$fails" -ne 0 ]; then
    say "self-test: $fails failure(s)"
    return 1
  fi
  say "self-test: PASS — 11 checks (PASS, NEEDS-LIVE-only, refusal, read-only allow-list)"
}

cmd_inject() {
  load_state
  say "== inject: a crash-looping Deployment $DEPLOYMENT in $NAMESPACE"
  kube apply -f - <<EOF
apiVersion: apps/v1
kind: Deployment
metadata:
  name: $DEPLOYMENT
  namespace: $NAMESPACE
  labels: { app: ops-proof, conveyor.nonagentic.ai/family: ops-proof }
spec:
  replicas: 1
  selector: { matchLabels: { app: ops-proof } }
  template:
    metadata: { labels: { app: ops-proof } }
    spec:
      securityContext:
        runAsNonRoot: true
        runAsUser: 65532
        seccompProfile: { type: RuntimeDefault }
      containers:
        - name: crash
          image: busybox:1.36
          command: ["sh", "-c", "echo injected failure; exit 1"]
          securityContext:
            allowPrivilegeEscalation: false
            capabilities: { drop: ["ALL"] }
          resources: { requests: { cpu: 10m, memory: 32Mi }, limits: { cpu: 50m, memory: 32Mi } }
EOF
  say "== wait for the pod to fail (the runbook's trigger)"
  for _ in $(seq 1 30); do
    waiting=$("${KUBECTL_SSH[@]}" "${KUBECTL[*]} -n $NAMESPACE get pods -l app=ops-proof -o jsonpath='{.items[*].status.containerStatuses[*].state.waiting.reason}'" 2>/dev/null || true)
    case "$waiting" in *CrashLoopBackOff*|*Error*) say "== pod is failing: $waiting"; return 0;; esac
    sleep 4
  done
  say "WARNING: the pod has not reached CrashLoopBackOff yet; continuing with the incident"
}

cmd_open() {
  load_state; board
  say "== ops.incident"
  local doc; doc=$(mktemp)
  python3 - "$doc" "$BOARD_ID" "$LIST_ID" <<'PY'
import json,sys
json.dump({"input": {"board_id": sys.argv[2], "list_id": sys.argv[3],
                     "service": "ops-proof", "severity": "sev2",
                     "title": "Incident: injected pod failure in the tenant ops namespace",
                     "evidence": {"detected_by": "scripts/ops-live-proof.sh",
                                  "namespace": "nonagentic-ops", "deployment": "ops-proof"}}}, open(sys.argv[1],"w"))
PY
  local out; out=$(ctl ops.incident "$(cat "$doc")") || die "ops.incident refused"
  INCIDENT_ID=$(printf '%s' "$out" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')
  save INCIDENT_ID "$INCIDENT_ID"; say "== incident $INCIDENT_ID"
}

cmd_triage() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"
  [ -n "${RUNBOOK_ID:-}" ] || die "RUNBOOK_ID is unset (a PUBLISHED procedure id)"
  say "== ops.triage"
  local doc; doc=$(mktemp)
  python3 - "$doc" "$INCIDENT_ID" "$RUNBOOK_ID" <<'PY'
import json,sys
json.dump({"input": {"incident_id": sys.argv[2], "severity": "sev2", "runbook_procedure_id": sys.argv[3],
                     "narrative": "The injected workload exits 1 on start; the runbook restarts it and reads the rollout back."}}, open(sys.argv[1],"w"))
PY
  ctl ops.triage "$(cat "$doc")" >/dev/null || die "ops.triage refused"
  say "== triaged (no cluster write)"
}

mitigation_input() {
  python3 - "$INCIDENT_ID" "$NAMESPACE" "$DEPLOYMENT" <<'PY'
import json,sys
print(json.dumps({"incident_id": sys.argv[1], "action": "ops.k8s_restart",
                  "input": {"namespace": sys.argv[2], "deployment": sys.argv[3]}}))
PY
}

cmd_request() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"
  # §6.5: an ops write must follow a recorded dry run of the same inner verb/input. The dry run
  # itself is gated, so it needs its own approved gate before `ops.mitigate` can be invoked.
  say "== approvals.request for ops.k8s_restart dry run"
  local doc; doc=$(mktemp)
  python3 - "$doc" "$INCIDENT_ID" "$NAMESPACE" "$DEPLOYMENT" <<'PY'
import json,sys
json.dump({"input": {"gate": "ops.k8s_restart", "kind": "action", "card_id": sys.argv[2],
                     "description": "Dry-run the restart of the injected crash-loop fixture before the mitigation",
                     "action": "ops.k8s_restart",
                     "input": {"namespace": sys.argv[3], "deployment": sys.argv[4]},
                     "evidence_waiver_reason": "ops drill on the injected disposable fixture in nonagentic-ops: dry run of the restart verb for the triaged incident; no governed baseline asset applies"}}, open(sys.argv[1],"w"))
PY
  local out; out=$(ctl approvals.request "$(cat "$doc")") || die "approvals.request refused for the dry run"
  DRY_RUN_APPROVAL_ID=$(printf '%s' "$out" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')
  save DRY_RUN_APPROVAL_ID "$DRY_RUN_APPROVAL_ID"
  say "== approvals.request for ops.mitigate"
  python3 - "$doc" "$INCIDENT_ID" "$NAMESPACE" "$DEPLOYMENT" <<'PY'
import json,sys
mitigation = {"incident_id": sys.argv[2], "action": "ops.k8s_restart",
              "input": {"namespace": sys.argv[3], "deployment": sys.argv[4]}}
# The CLI unwraps a top-level "input" member, so the document is nested once more.
json.dump({"input": {"gate": "ops.mitigate", "kind": "ops", "card_id": sys.argv[2],
                     "description": "Restart the injected workload after the crash-loop runbook selected it",
                     "action": "ops.mitigate", "input": mitigation,
                     "evidence_waiver_reason": "ops drill on the injected disposable fixture in nonagentic-ops: the crash-loop runbook is the evidence and no governed baseline asset applies"}}, open(sys.argv[1],"w"))
PY
  out=$(ctl approvals.request "$(cat "$doc")") || die "approvals.request refused"
  APPROVAL_ID=$(printf '%s' "$out" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')
  save APPROVAL_ID "$APPROVAL_ID"
  say "== approvals $DRY_RUN_APPROVAL_ID (ops.k8s_restart dry run) and $APPROVAL_ID (ops.mitigate) requested — a HUMAN must decide both; then run: $0 wait && $0 mitigate"
}

cmd_wait() {
  load_state; [ -n "${APPROVAL_ID:-}" ] || die "run request first"
  say "== waiting for human decisions on $APPROVAL_ID${DRY_RUN_APPROVAL_ID:+ and $DRY_RUN_APPROVAL_ID} (never decided by the requesting actor)"
  for _ in $(seq 1 120); do
    statuses=$(printf '{"card_id":"%s","limit":50}' "${INCIDENT_ID:-}" | ctl approvals.list 2>/dev/null \
      | python3 -c 'import json,sys; d=json.load(sys.stdin); items=d.get("items",[]) if isinstance(d,dict) else d; by={a.get("id"):a.get("status","") for a in items}; print(" ".join(by.get(x,"") for x in sys.argv[1:]))' "$APPROVAL_ID" "${DRY_RUN_APPROVAL_ID:-}" 2>/dev/null || true)
    read -r main_status dry_status <<<"$statuses"
    if [ -z "${DRY_RUN_APPROVAL_ID:-}" ]; then dry_status=approved; fi
    case "$main_status $dry_status" in
      "approved approved") say "== approved"; return 0;;
      *rejected*|*cancelled*) die "an approval is rejected or cancelled: $statuses";;
    esac
    sleep 5
  done
  die "no decision within 10 minutes"
}

cmd_mitigate() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"; [ -n "${APPROVAL_ID:-}" ] || die "run request first"
  if [ -n "${DRY_RUN_APPROVAL_ID:-}" ]; then
    say "== ops.k8s_restart dry run under $DRY_RUN_APPROVAL_ID"
    local dry; dry=$(python3 - "$NAMESPACE" "$DEPLOYMENT" <<'PY'
import json,sys
print(json.dumps({"namespace": sys.argv[1], "deployment": sys.argv[2], "dry_run": True}))
PY
)
    invoke_gated ops.k8s_restart "$DRY_RUN_APPROVAL_ID" "$dry" >/dev/null || die "the ops.k8s_restart dry run was refused"
    say "== dry run recorded"
  fi
  say "== ops.mitigate under $APPROVAL_ID"
  local doc; doc=$(mktemp); mitigation_input > "$doc"
  invoke_gated ops.mitigate "$APPROVAL_ID" "$(cat "$doc")" >/dev/null || die "ops.mitigate refused"
  say "== mitigated: the restart was applied and read back"
}

cmd_resolve() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"
  say "== ops.postmortem"
  local doc; doc=$(mktemp)
  python3 - "$doc" "$INCIDENT_ID" <<'PY'
import json,sys
json.dump({"input": {"incident_id": sys.argv[2],
                     "evidence": {"read_back": "deployment restart observed", "method": "scripts/ops-live-proof.sh"},
                     "postmortem": {"title": "Postmortem: injected crash loop in nonagentic-ops",
                                    "body": "An injected workload in the tenant ops namespace exited 1 on start. The crash-loop runbook triaged it with no cluster write, a human approved the restart, the write read back, and the incident resolved. Not systemic: the workload is a proof fixture.",
                                    "systemic": False}}}, open(sys.argv[1],"w"))
PY
  ctl ops.postmortem "$(cat "$doc")" >/dev/null || die "ops.postmortem refused"
  say "== postmortem written"
  say "== ops.resolve"
  printf '{"incident_id":"%s"}' "$INCIDENT_ID" > "$doc"
  local wrapped; wrapped=$(mktemp); python3 - "$doc" "$wrapped" <<'PY'
import json,sys
json.dump({"input": json.load(open(sys.argv[1]))}, open(sys.argv[2],"w"))
PY
  ctl ops.resolve "$(cat "$wrapped")" >/dev/null || die "ops.resolve refused"
  say "== resolved"
}

cmd_assert() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"
  printf '{"id":"%s"}' "$INCIDENT_ID" | ctl cards.get > /tmp/ops-live-card.json || die "cards.get failed"
  python3 - <<'PY'
import json,sys
card = json.load(open("/tmp/ops-live-card.json"))
card = card.get("card", card)
meta = card.get("meta", {})
required = ["service", "severity", "detected_at", "mitigated_at", "resolved_at", "runbook_procedure_id", "postmortem_asset_id"]
missing = [k for k in required if not meta.get(k)]
if missing:
    print(f"FAILED: the incident meta is missing {missing}: {meta}", file=sys.stderr); sys.exit(1)
print(f"ASSERT OK: {card.get('name')} meta={ {k: meta[k] for k in required} }")
PY
}

cmd_cleanup() {
  load_state
  kube delete deployment "$DEPLOYMENT" -n "$NAMESPACE" --ignore-not-found
  rm -f "$STATE"
  say "== fixture removed"
}

case "${1:-}" in
  --claim) cmd_claim "${2:-}"; exit $?;;
  --self-test) cmd_self_test; exit $?;;
  inject|open|triage|request|wait|mitigate|resolve|assert|cleanup) require_transport;;
esac

case "${1:-}" in
  inject) cmd_inject;;
  open) cmd_open;;
  triage) cmd_triage;;
  request) cmd_request;;
  wait) cmd_wait;;
  mitigate) cmd_mitigate;;
  resolve) cmd_resolve;;
  assert) cmd_assert;;
  cleanup) cmd_cleanup;;
  *) die "usage: $0 {inject|open|triage|request|wait|mitigate|resolve|assert|cleanup}";;
esac
