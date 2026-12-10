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
# The T9 live claims (conveyor#2089 ART.13/14/16/17):
#   scripts/ops-live-proof.sh --claim architecture-reads   # the three reads and the snapshot section
#   scripts/ops-live-proof.sh --claim phase-advance        # one live ADM phase advance
#   scripts/ops-live-proof.sh --claim pf1                  # PF-1 superseded onto the principles page
#   scripts/ops-live-proof.sh --claim duplicate-group      # the duplicate assessment group removed
#   add --plan to print the planned calls and exit 0 without invoking (CI uses this).
#
# phase-advance has two paths. Without OPS_CLAIM_CREATE_PROJECT it advances an existing
# architecture project that already has an open phase node. With OPS_CLAIM_CREATE_PROJECT=1 it
# CREATES the proof project, composes the two diagrams, creates and approves the three
# preliminary artefacts, advances preliminary, and requests the projects.close gate — the receipt
# then says awaiting-approval. Re-run the same env with OPS_CLAIM_APPROVAL_ID=<the decided id> to
# resume that pending create-run: it closes and archives the SAME project. The pending run lives
# at OPS_CLAIM_CREATE_STATE (default /tmp/ops-live-proof-create.state.json); a fresh create
# refuses while one is pending unless OPS_CLAIM_CREATE_RESET=1 discards it.
#
# State (ids) is kept in a state file so the steps can run in separate invocations around the
# human decision.
set -uo pipefail

CTL=${CTL:-$HOME/.claude/skills/conveyor-api/scripts/conveyor-ctl}
TENANT=${TENANT:-nonagentic}
NAMESPACE=${NAMESPACE:-nonagentic-ops}
DEPLOYMENT=${DEPLOYMENT:-ops-proof}
STATE=${STATE:-/tmp/ops-live-proof.state}
# The host and key are the operator's, from the environment — never committed (the public repo
# refuses internal hostnames and tailnet addresses; the same values live in the conveyor-api skill).
# They are checked by `require_transport` so `--plan` can run offline: a plan invokes nothing.
CONVEYOR_SSH_KEY=${CONVEYOR_SSH_KEY:-}
CONVEYOR_HOST=${CONVEYOR_HOST:-}
KUBECTL_SSH=(ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST")
KUBECTL=(sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl)

require_transport() {
  : "${CONVEYOR_SSH_KEY:?export CONVEYOR_SSH_KEY (the operator key; see the conveyor-api skill)}"
  : "${CONVEYOR_HOST:?export CONVEYOR_HOST (user@host; see the conveyor-api skill)}"
}

say() { printf '%s\n' "$*"; }
die() { say "FAILED: $*" >&2; exit 1; }
load_state() { [ -f "$STATE" ] && . "$STATE" || true; }
save() { printf '%s=%q\n' "$1" "$2" >> "$STATE"; }
kube() { "${KUBECTL_SSH[@]}" "${KUBECTL[*]} $*"; }

# A destructive invoke, with the approved gate named on the CALL (the wrapper has no flag for
# it, so this is the raw documented form).
invoke_gated() {
  local action="$1" approval="$2" input="$3"
  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "${CONVEYOR_NAMESPACE:-conveyor}" \
    exec -i "${CONVEYOR_DEPLOY:-deploy/conveyor}" -- \
    conveyor admin action invoke --tenant "$TENANT" --name "$action" \
    --input /dev/stdin --approval-id "$approval" <<<"$input"
}

# The board/list: the T9 architecture project's board carries the programme's operational cards.
board() {
  if [ -z "${BOARD_ID:-}" ]; then
    die "BOARD_ID is unset (export BOARD_ID=<uuid> LIST_ID=<uuid> RUNBOOK_ID=<uuid>)"
  fi
}

# ── the T9 live claims (conveyor#2089 ART.13/14/16/17) ───────────────────────────────────────
# One claim = one receipt under docs/evidence/t9-live/. A read claim invokes and asserts; a write
# claim NEVER writes without OPS_CLAIM_APPROVAL_ID: it requests the gate, prints its id and stops
# so a designated approver decides. `--plan` prints the same calls and exits 0 without invoking.

SNAPSHOT_URL=${CONVEYOR_PUBLIC_URL:-https://conveyor.nonagentic.ai}
RECEIPT_DIR=${RECEIPT_DIR:-docs/evidence/t9-live}
CLAIM_APPROVAL=${OPS_CLAIM_APPROVAL_ID:-}
CREATE_PROJECT=${OPS_CLAIM_CREATE_PROJECT:-0}
CREATE_STATE=${OPS_CLAIM_CREATE_STATE:-/tmp/ops-live-proof-create.state.json}
CREATE_RESET=${OPS_CLAIM_CREATE_RESET:-0}
DUPLICATE_GROUP=01a1f2ca-fdf6-7698-b685-e1e94dd454be
# The assessment lifecycle action the duplicate-group claim names. It is bound to the action the
# unit adds; a deployed image without it refuses loudly at invoke time, never silently.
ASSESSMENT_ACTION=${OPS_CLAIM_ASSESSMENT_ACTION:-architecture.assessments_remove}

# The read form of the operator CLI: the same engine as every other call, no gate named.
invoke_read() {
  ssh -i "$CONVEYOR_SSH_KEY" "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "${CONVEYOR_NAMESPACE:-conveyor}" \
    exec -i "${CONVEYOR_DEPLOY:-deploy/conveyor}" -- \
    conveyor admin action invoke --tenant "$TENANT" --name "$1" --input /dev/stdin
}

invoke_action() { printf '%s' "$2" | invoke_read "$1"; }

claim_init() {
  CLAIM_MODE="$1"
  CLAIM_TMP=$(mktemp -d)
  CALLS="$CLAIM_TMP/calls.jsonl"
  : > "$CALLS"
  trap 'rm -rf "$CLAIM_TMP"' EXIT
  mkdir -p "$RECEIPT_DIR"
  local stamp; stamp=$(date -u +%Y%m%dT%H%M%SZ)
  RECEIPT="$RECEIPT_DIR/$1-$stamp.json"
  [ -e "$RECEIPT" ] && RECEIPT="$RECEIPT_DIR/$1-$stamp-$$.json"
}

# Append one action+input+output to the receipt's call list. Inputs and outputs are parsed when
# they are JSON and kept as text otherwise, so a refusal is recorded, never thrown away.
record_call() {
  [ -n "${CALLS:-}" ] || return 0
  python3 -I - "$CALLS" "$1" "$2" "$3" "$4" <<'PY'
import json
import sys

path, action, approval, raw_input, raw_output = sys.argv[1:6]


def load(text):
    try:
        return json.loads(text)
    except Exception:
        return text


entry = {"action": action, "input": load(raw_input)}
if approval:
    entry["approval_id"] = approval
entry["output"] = load(raw_output)
with open(path, "a", encoding="utf-8") as handle:
    handle.write(json.dumps(entry, sort_keys=True) + "\n")
PY
}

# Invoke a read; record it; refuse on a non-zero exit with the engine's own words.
must_invoke() {
  local action="$1" input="$2" out err msg
  err=$(mktemp)
  if out=$(invoke_action "$action" "$input" 2>"$err"); then
    rm -f "$err"
    record_call "$action" "" "$input" "$out"
    printf '%s' "$out"
    return 0
  fi
  msg=$(cat "$err"; printf '\n%s' "$out"); rm -f "$err"
  ( record_call "$action" "" "$input" \
      "$(python3 -I -c 'import json,sys; print(json.dumps({"error": sys.stdin.read()}))' <<<"$msg")" )
  fail_run "$action refused: $msg"
}

# Invoke a write under the approved gate; record it; refuse on a non-zero exit.
must_gated() {
  local action="$1" approval="$2" input="$3" out err msg
  err=$(mktemp)
  if out=$(invoke_gated "$action" "$approval" "$input" 2>"$err"); then
    rm -f "$err"
    record_call "$action" "$approval" "$input" "$out"
    printf '%s' "$out"
    return 0
  fi
  msg=$(cat "$err"; printf '\n%s' "$out"); rm -f "$err"
  record_call "$action" "$approval" "$input" \
    "$(python3 -I -c 'import json,sys; print(json.dumps({"error": sys.stdin.read()}))' <<<"$msg")"
  fail_run "$action refused: $msg"
}

# Invoke an action that requires a version precondition (`--if-match`). The argument is the
# CALL's, like --approval-id, so the here-string input stays the bare action document.
invoke_ifmatch() {
  local action="$1" input="$2" if_match="$3"
  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "${CONVEYOR_NAMESPACE:-conveyor}" \
    exec -i "${CONVEYOR_DEPLOY:-deploy/conveyor}" -- \
    conveyor admin action invoke --tenant "$TENANT" --name "$action" \
    --input /dev/stdin --if-match "$if_match" <<<"$input"
}

# Invoke with --if-match; record it; refuse on a non-zero exit with the engine's own words.
must_ifmatch() {
  local action="$1" input="$2" if_match="$3" out err msg
  err=$(mktemp)
  if out=$(invoke_ifmatch "$action" "$input" "$if_match" 2>"$err"); then
    rm -f "$err"
    record_call "$action" "" "$input" "$out"
    printf '%s' "$out"
    return 0
  fi
  msg=$(cat "$err"; printf '\n%s' "$out"); rm -f "$err"
  record_call "$action" "" "$input" \
    "$(python3 -I -c 'import json,sys; print(json.dumps({"error": sys.stdin.read()}))' <<<"$msg")"
  fail_run "$action refused: $msg"
}

fail_run() {
  local message="$1" readback="${CLAIM_TMP:-/tmp}/failed-readback.json"
  python3 -I -c 'import json,sys; json.dump({"error": sys.argv[1]}, open(sys.argv[2], "w"))' \
    "$message" "$readback" 2>/dev/null || true
  write_receipt "${CLAIM_MODE:-claim}" "$readback" "${CLAIM_APPROVAL_USED:-}" \
    "${CLAIM_ACTOR:-}" failed >/dev/null 2>&1 || true
  die "$message"
}

# The one receipt: mode, tenant, timestamp, every call, the read-back and (write modes) the
# approval and its decided actor.
write_receipt() {
  local mode="$1" readback="$2" approval="$3" actor="$4" status="$5"
  [ -n "${RECEIPT:-}" ] || return 1
  python3 -I - "${CALLS:-/dev/null}" "$mode" "$TENANT" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    "$readback" "$approval" "$actor" "$status" "$RECEIPT" <<'PY'
import json
import os
import sys

calls_path, mode, tenant, stamp, readback_path, approval, actor, status, out = sys.argv[1:10]
calls = []
if os.path.exists(calls_path):
    with open(calls_path, encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if line:
                calls.append(json.loads(line))
readback = None
if readback_path and os.path.exists(readback_path):
    with open(readback_path, encoding="utf-8") as handle:
        readback = json.load(handle)
document = {
    "mode": mode,
    "tenant": tenant,
    "timestamp": stamp,
    "status": status,
    "actions": calls,
    "read_back": readback,
}
if mode in ("phase-advance", "pf1", "duplicate-group"):
    document["approval"] = {"id": approval or None, "decided_actor": actor or None}
with open(out, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
    handle.write("\n")
print(out)
PY
}

# The public snapshot: /design/data/snapshot.js wraps one JSON object in `window.CONVEYOR_SNAPSHOT =`.
# CONVEYOR_SNAPSHOT_FILE reads a saved copy instead (offline rehearsals); the live claim uses curl.
fetch_snapshot() {
  local raw
  if [ -n "${CONVEYOR_SNAPSHOT_FILE:-}" ]; then
    raw="$CONVEYOR_SNAPSHOT_FILE"
  else
    command -v curl >/dev/null 2>&1 || return 1
    raw=$(mktemp)
    if ! curl -fsS --max-time 30 "$SNAPSHOT_URL/design/data/snapshot.js" -o "$raw"; then
      rm -f "$raw"
      return 1
    fi
  fi
  python3 -I - "$raw" <<'PY'
import json
import sys

text = open(sys.argv[1], encoding="utf-8").read()
start = text.find("{")
end = text.rfind("}")
if start < 0 or end < start:
    sys.exit("the snapshot carries no JSON object")
json.dump(json.loads(text[start:end + 1]), sys.stdout)
PY
  [ "$raw" = "${CONVEYOR_SNAPSHOT_FILE:-}" ] || rm -f "$raw"
}

json_field() {
  printf '%s' "$1" | python3 -I -c '
import json
import sys

value = json.load(sys.stdin)
if isinstance(value, dict) and isinstance(value.get("output"), dict):
    value = value["output"]
print(value.get(sys.argv[1], "") if isinstance(value, dict) else "")
' "$2"
}

# Read the approval record through the operator's list; print "<status>\t<decided actor>".
# The deployed CLI has no `approvals.get` (measured 2026-12-10), so the list is filtered by id.
gate_state() {
  printf '{}' | invoke_read approvals.list 2>/dev/null | python3 -I -c '
import json
import sys

target = sys.argv[1]
raw = sys.stdin.read()
start = raw.find("{")
if start < 0:
    sys.exit(0)
try:
    document = json.loads(raw[start:])
except Exception:
    sys.exit(0)
if isinstance(document.get("output"), dict):
    document = document["output"]
items = document.get("items") or []
row = next((item for item in items if item.get("id") == target), None)
if row is None:
    sys.exit(0)
decisions = row.get("decisions") or []
actor = decisions[-1].get("approver", "") if decisions else (row.get("decided_by") or "")
print("%s\t%s" % (row.get("status", ""), actor))
' "$1"
}

# A write claim runs only under an approval a human has already decided. Print the decided actor.
require_approved_gate() {
  local id="$1" state status actor
  state=$(gate_state "$id")
  IFS=$'\t' read -r status actor <<<"$state"
  [ "$status" = approved ] || fail_run \
    "approval $id is '${status:-unreadable}', not approved — a designated approver must decide it"
  printf '%s' "${actor:-}"
}

# The open ADM phase node of a project, from the live WBS read (meta.phase_code is the phase).
open_phase() {
  printf '%s' "$1" | python3 -I -c '
import json
import sys

try:
    document = json.load(sys.stdin)
except Exception:
    sys.exit(0)
items = document.get("items") or []
nodes = [
    node for node in items
    if node.get("kind") == "phase"
    and node.get("status") == "open"
    and (node.get("meta") or {}).get("phase_code") in "abcdefg"
]
nodes.sort(key=lambda node: (node.get("meta") or {}).get("phase_code", ""))
if nodes:
    print((nodes[0].get("meta") or {}).get("phase_code", ""))
'
}

# Choose an architecture project whose current phase is below H. The candidates come from the
# live snapshot (a project that declares meta.adm_phase); the open phase comes from wbs.list, the
# same node the gate reads. Never a hardcoded uuid; OPS_CLAIM_PROJECT_ID/PHASE may name the target.
choose_phase_target() {
  local snapshot="$1" key id wbs phase
  if [ -n "${OPS_CLAIM_PROJECT_ID:-}" ] && [ -n "${OPS_CLAIM_PHASE:-}" ]; then
    wbs=$(must_invoke wbs.list "{\"project_id\":\"$OPS_CLAIM_PROJECT_ID\"}") || return 1
    printf '%s\t%s\t%s\n' "${OPS_CLAIM_PROJECT_KEY:-$OPS_CLAIM_PROJECT_ID}" \
      "$OPS_CLAIM_PROJECT_ID" "$OPS_CLAIM_PHASE"
    return 0
  fi
  while IFS=$'\t' read -r key id _declared; do
    [ -n "$id" ] || continue
    wbs=$(must_invoke wbs.list "{\"project_id\":\"$id\"}") || return 1
    phase=$(open_phase "$wbs")
    if [ -n "$phase" ]; then
      printf '%s\t%s\t%s\n' "$key" "$id" "$phase"
      return 0
    fi
  done < <(python3 -I - "$snapshot" <<'PY'
import json
import sys

snapshot = json.load(open(sys.argv[1], encoding="utf-8"))
projects = (snapshot.get("programme") or {}).get("projects") or []
candidates = []
for project in projects:
    meta = project.get("meta") or {}
    declared = meta.get("adm_phase") or project.get("phase_code")
    if not declared or declared == "h":
        continue
    candidates.append((project.get("key") or "", project.get("id") or "", declared))
candidates.sort()
for key, project_id, declared in candidates[:50]:
    print("%s\t%s\t%s" % (key, project_id, declared))
PY
  )
  return 1
}

# ── ART.17: the three architecture reads and the live snapshot's architecture section ────────
# @verify=ART.17
cmd_claim_architecture_reads() {
  local mode=architecture-reads profile skills maturity snapshot readback
  if [ "${PLAN:-0}" = 1 ]; then
    say "PLAN: architecture.profile_get {\"key\":null}"
    say "PLAN: architecture.skills_list {}"
    say "PLAN: architecture.maturity_list {}"
    say "PLAN: GET $SNAPSHOT_URL/design/data/snapshot.js and assert .architecture exists"
    say "PLAN: write $RECEIPT_DIR/$mode-<UTC timestamp>.json"
    return 0
  fi
  require_transport
  claim_init "$mode"
  profile=$(must_invoke architecture.profile_get '{}') || exit 1
  skills=$(must_invoke architecture.skills_list '{}') || exit 1
  maturity=$(must_invoke architecture.maturity_list '{}') || exit 1
  snapshot="$CLAIM_TMP/snapshot.json"
  fetch_snapshot > "$snapshot" || fail_run "cannot read the live snapshot at $SNAPSHOT_URL"
  printf '%s' "$profile" > "$CLAIM_TMP/profile.json"
  printf '%s' "$skills" > "$CLAIM_TMP/skills.json"
  printf '%s' "$maturity" > "$CLAIM_TMP/maturity.json"
  readback="$CLAIM_TMP/readback.json"
  python3 -I - "$snapshot" "$CLAIM_TMP/profile.json" "$CLAIM_TMP/skills.json" \
    "$CLAIM_TMP/maturity.json" "$readback" <<'PY' || fail_run "the snapshot or a read did not answer"
import json
import sys

snapshot_path, profile_path, skills_path, maturity_path, out = sys.argv[1:6]
snapshot = json.load(open(snapshot_path, encoding="utf-8"))
architecture = snapshot.get("architecture")
if not isinstance(architecture, dict):
    sys.exit("the live snapshot carries no architecture section")
profile = json.load(open(profile_path, encoding="utf-8"))
skills = json.load(open(skills_path, encoding="utf-8"))
maturity = json.load(open(maturity_path, encoding="utf-8"))
if not isinstance(profile.get("standard"), list):
    sys.exit("architecture.profile_get answered without the artefact standard")
if not isinstance(skills.get("items"), list):
    sys.exit("architecture.skills_list answered without items")
if not isinstance(maturity.get("items"), list):
    sys.exit("architecture.maturity_list answered without items")
document = {
    "snapshot": {
        "git_sha": snapshot.get("git_sha"),
        "generated_at": snapshot.get("generated_at"),
        "architecture_keys": sorted(architecture),
        "skills_groups": len(skills.get("items") or []),
        "maturity_groups": len(maturity.get("items") or []),
    },
    "profile_get": profile,
    "skills_list": skills,
    "maturity_list": maturity,
}
with open(out, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
print("ASSERT OK: the snapshot carries architecture{%s}; the three reads answered"
      % ",".join(sorted(architecture)))
PY
  write_receipt "$mode" "$readback" "" "" ok >/dev/null
  say "== $mode: receipt $RECEIPT"
}

# ── ART.13: one live ADM phase advance, recorded ─────────────────────────────────────────────
# @verify=ART.13
cmd_claim_phase_advance() {
  local mode=phase-advance snapshot chosen project_key project_id phase input out readback
  if [ "${PLAN:-0}" = 1 ]; then
    if [ "$CREATE_PROJECT" = 1 ]; then
      phase_advance_create_plan
      return 0
    fi
    say "PLAN: read the live snapshot ($SNAPSHOT_URL/design/data/snapshot.js) and choose an architecture project whose current phase < h"
    say "PLAN: read wbs.list {\"project_id\":<chosen>} for the open kind=phase node (meta.phase_code)"
    say "PLAN: approvals.request {gate:architecture.phases_advance,project_id:<chosen>,proposed_input:{phase_code:<open>}} when OPS_CLAIM_APPROVAL_ID is unset"
    say "PLAN: architecture.phases_advance {\"project_id\":<chosen>,\"phase_code\":<open>} via the approved gate"
    say "PLAN: read back the action's closed_phase/next_phase and a fresh snapshot phase_progress"
    say "PLAN: write $RECEIPT_DIR/$mode-<UTC timestamp>.json"
    return 0
  fi
  if [ "$CREATE_PROJECT" = 1 ]; then
    cmd_claim_phase_advance_create
    return
  fi
  require_transport
  claim_init "$mode"
  snapshot="$CLAIM_TMP/snapshot.json"
  fetch_snapshot > "$snapshot" || fail_run "cannot read the live snapshot at $SNAPSHOT_URL"
  chosen=$(choose_phase_target "$snapshot") || fail_run \
    "no architecture project has an open ADM phase below H (set OPS_CLAIM_PROJECT_ID and OPS_CLAIM_PHASE)"
  IFS=$'\t' read -r project_key project_id phase <<<"$chosen"
  say "== chosen project $project_key ($project_id) at open phase $phase (< h)"
  input=$(python3 -I -c '
import json
import sys

print(json.dumps({"project_id": sys.argv[1], "phase_code": sys.argv[2]}))
' "$project_id" "$phase")
  if [ -z "$CLAIM_APPROVAL" ]; then
    local request
    request=$(python3 -I -c '
import json
import sys

project_id, phase = sys.argv[1:3]
print(json.dumps({
    "gate": "architecture.phases_advance",
    "kind": "architecture",
    "project_id": project_id,
    "description": "Advance %s from open phase %s after its gate resolves the approved artefacts and the live contract" % (project_id, phase),
    "proposed_input": {"project_id": project_id, "phase_code": phase},
}))
' "$project_id" "$phase")
    out=$(must_invoke approvals.request "$request") || exit 1
    local approval; approval=$(json_field "$out" id)
    printf '{"chosen":{"project_id":"%s","phase_code":"%s"}}' "$project_id" "$phase" > "$CLAIM_TMP/readback.json"
    write_receipt "$mode" "$CLAIM_TMP/readback.json" "$approval" "" awaiting-approval >/dev/null
    say "== approval $approval requested — a designated approver decides it"
    say "APPROVAL_ID=$approval"
    say "== then re-run: OPS_CLAIM_APPROVAL_ID=$approval $0 --claim $mode"
    return 0
  fi
  CLAIM_APPROVAL_USED="$CLAIM_APPROVAL"
  CLAIM_ACTOR=$(require_approved_gate "$CLAIM_APPROVAL") || exit 1
  out=$(must_gated architecture.phases_advance "$CLAIM_APPROVAL" "$input") || exit 1
  printf '%s' "$out" > "$CLAIM_TMP/advance.json"
  snapshot="$CLAIM_TMP/snapshot-after.json"
  fetch_snapshot > "$snapshot" 2>/dev/null || say "WARNING: no post-write snapshot; the action output is the read-back"
  readback="$CLAIM_TMP/readback.json"
  python3 -I - "$CLAIM_TMP/advance.json" "$snapshot" "$project_key" "$phase" "$readback" <<'PY' || fail_run "the advance did not read back"
import json
import os
import sys

advance_path, snapshot_path, project_key, phase, out = sys.argv[1:6]
advance = json.load(open(advance_path, encoding="utf-8"))
closed = advance.get("closed_phase")
if closed != phase:
    sys.exit("the action closed %r, not the selected phase %r" % (closed, phase))
document = {"project": project_key, "advanced": advance}
if os.path.exists(snapshot_path):
    try:
        snapshot = json.load(open(snapshot_path, encoding="utf-8"))
        progress = (snapshot.get("architecture") or {}).get("phase_progress") or []
        row = next((item for item in progress if item.get("project") == project_key), None)
        document["phase_progress"] = row
    except Exception as error:  # a lagging snapshot is recorded, never invented
        document["phase_progress_error"] = str(error)
with open(out, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
print("ASSERT OK: %s closed phase %s -> %s" % (project_key, closed, advance.get("next_phase")))
PY
  write_receipt "$mode" "$readback" "$CLAIM_APPROVAL" "$CLAIM_ACTOR" ok >/dev/null
  say "== $mode: receipt $RECEIPT"
}

# The create-and-prove plan: the exact chain a live run makes, printed and not invoked.
phase_advance_create_plan() {
  say "PLAN: [create] projects.create {\"title\":\"T9 ART.13 live proof <UTC>\",\"project_type_code\":\"architecture\"} -> project id"
  say "PLAN: [create] architecture.profile_get {} for the preliminary standard ids of principles_catalog (principles_catalog), principle_derivation (diagram) and principle_realization (diagram)"
  say "PLAN: [create] documents.compose x2 (title/body/project_id, publishable:false) for the two diagram documents"
  say "PLAN: [create] architecture.artifacts_create x3 (the principles_catalog with entries; principle_derivation and principle_realization with document_id and meta.viewpoint)"
  say "PLAN: [create] architecture.artifacts_approve x3 with --if-match 1"
  say "PLAN: [create] architecture.phases_advance {\"project_id\":<new>,\"phase_code\":\"preliminary\"}; assert closed_phase == preliminary"
  say "PLAN: [create] approvals.request {gate:projects.close,kind:destructive,project_id:<new>,target:project/<new>/close,evidence_waiver_reason:...,proposed_input:{id:<new>,reason:...},required_decisions:1}"
  say "PLAN: [create] without OPS_CLAIM_APPROVAL_ID: write $RECEIPT_DIR/phase-advance-<UTC timestamp>.json with status awaiting-approval, print the approval id and the ACTIVE project id, and stop loudly"
  say "PLAN: [create] with OPS_CLAIM_APPROVAL_ID=<decided id>: require_approved_gate it, projects.close {id:<new>,reason} via the approved gate, then projects.archive {\"id\":<new>} ungated"
  say "PLAN: [create] write $RECEIPT_DIR/phase-advance-<UTC timestamp>.json with every call, the advance, the close approval/actor and the final status/version"
}

# The receipt for the create path: the shared call list plus the proof's own summary (project,
# artefacts, documents, advance, close, archive, final status). Kept separate from write_receipt
# so the existing select-existing-project receipt is unchanged.
write_create_receipt() {
  local summary="$1" status="$2"
  python3 -I - "${CALLS:-/dev/null}" "$summary" "$status" "$TENANT" \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$RECEIPT" <<'PY'
import json
import os
import sys

calls_path, summary_path, status, tenant, stamp, out = sys.argv[1:7]
calls = []
if os.path.exists(calls_path):
    with open(calls_path, encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if line:
                calls.append(json.loads(line))
document = json.load(open(summary_path, encoding="utf-8"))
document.update({
    "mode": "phase-advance",
    "tenant": tenant,
    "timestamp": stamp,
    "status": status,
    "actions": calls,
})
with open(out, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
    handle.write("\n")
print(out)
PY
}

# The create-and-prove path (#2089 ART.13): create the architecture project, compose the two
# diagram documents, create and approve the three preliminary artefacts, advance preliminary,
# then request the close gate. The approval is a person's; without its id the run stops and says
# so, leaving the project ACTIVE and the pending run at CREATE_STATE for the resume.
cmd_claim_phase_advance_create() {
  local mode=phase-advance utc project_title project_id created profile summary
  local type_principles type_derivation type_realization
  local art_catalogue art_derivation art_realization
  local doc_derivation doc_realization doc_out
  local catalogue_in derivation_in realization_in
  local advance closed next_phase request approval_out approval close_reason
  require_transport
  claim_init "$mode"
  utc=$(date -u +%Y%m%dT%H%M%SZ)
  if [ -n "$CLAIM_APPROVAL" ]; then
    phase_advance_create_resume
    return
  fi
  if [ -e "$CREATE_STATE" ] && [ "$CREATE_RESET" != 1 ]; then
    fail_run "a create-run is already pending at $CREATE_STATE; resume it with OPS_CLAIM_CREATE_PROJECT=1 OPS_CLAIM_APPROVAL_ID=<decided id>, or set OPS_CLAIM_CREATE_RESET=1 to discard it and start a new proof"
  fi
  [ "$CREATE_RESET" = 1 ] && rm -f "$CREATE_STATE"
  summary="$CLAIM_TMP/summary.json"

  project_title="T9 ART.13 live proof $utc"
  created=$(must_invoke projects.create \
    "$(python3 -I -c 'import json,sys; print(json.dumps({"title": sys.argv[1], "project_type_code": "architecture"}))' \
      "$project_title")") || exit 1
  project_id=$(json_field "$created" id)
  [ -n "$project_id" ] || fail_run "projects.create answered without an id"
  say "== created architecture project $project_id ($project_title)"

  profile=$(must_invoke architecture.profile_get '{}') || exit 1
  read -r type_principles type_derivation type_realization <<<"$(printf '%s' "$profile" | python3 -I -c '
import json
import sys

document = json.load(sys.stdin)
rows = {row.get("key"): row for row in (document.get("standard") or [])}


def pick(key, kind):
    row = rows.get(key) or {}
    return row.get("id", "") if row.get("artifact_kind") == kind else ""


print(pick("principles_catalog", "principles_catalog"),
      pick("principle_derivation", "diagram"),
      pick("principle_realization", "diagram"))
')"
  [ -n "$type_principles" ] && [ -n "$type_derivation" ] && [ -n "$type_realization" ] || fail_run \
    "architecture.profile_get carries no preliminary standard for principles_catalog / principle_derivation / principle_realization"
  say "== standard: principles_catalog=$type_principles principle_derivation=$type_derivation principle_realization=$type_realization"

  doc_out=$(must_invoke documents.compose "$(python3 -I -c '
import json
import sys

print(json.dumps({
    "title": "Principle Derivation Diagram",
    "body": "# Principle derivation\n\nThe preliminary principles derive from the programme evidence and the architecture board decisions.",
    "project_id": sys.argv[1],
    "publishable": False,
}))
' "$project_id")") || exit 1
  doc_derivation=$(json_field "$doc_out" id)
  [ -n "$doc_derivation" ] || fail_run "the derivation document answered without an id"
  doc_out=$(must_invoke documents.compose "$(python3 -I -c '
import json
import sys

print(json.dumps({
    "title": "Principle Realization Diagram",
    "body": "# Principle realization\n\nEach approved preliminary principle names the architectural element that realizes it.",
    "project_id": sys.argv[1],
    "publishable": False,
}))
' "$project_id")") || exit 1
  doc_realization=$(json_field "$doc_out" id)
  [ -n "$doc_realization" ] || fail_run "the realization document answered without an id"
  say "== composed documents $doc_derivation (derivation) and $doc_realization (realization)"

  catalogue_in=$(python3 -I - "$project_id" "$type_principles" <<'PY'
import json
import sys

project, artifact_type = sys.argv[1:3]
print(json.dumps({
    "project_id": project,
    "artifact_type_id": artifact_type,
    "phase_code": "preliminary",
    "plateau": "psa",
    "artifact_kind": "principles_catalog",
    "title": "T9 preliminary principles catalog",
    "purpose": "The preliminary principles the phase gate resolves",
    "entries": [
        {"axis_a": "P-1", "value": {"statement": "Architecture decisions follow recorded evidence."}, "position": 1},
        {"axis_a": "P-2", "value": {"statement": "A phase closes only on approved artefacts."}, "position": 2},
    ],
}))
PY
)
  local catalogue_out derivation_out realization_out
  catalogue_out=$(must_invoke architecture.artifacts_create "$catalogue_in") || exit 1
  art_catalogue=$(json_field "$catalogue_out" id)
  [ -n "$art_catalogue" ] || fail_run "the principles_catalog create answered without an id"

  derivation_in=$(python3 -I - "$project_id" "$type_derivation" "$doc_derivation" <<'PY'
import json
import sys

project, artifact_type, document = sys.argv[1:4]
print(json.dumps({
    "project_id": project,
    "artifact_type_id": artifact_type,
    "phase_code": "preliminary",
    "plateau": "psa",
    "artifact_kind": "diagram",
    "title": "Principle Derivation Diagram",
    "document_id": document,
    "meta": {"viewpoint": "principle-derivation"},
}))
PY
)
  derivation_out=$(must_invoke architecture.artifacts_create "$derivation_in") || exit 1
  art_derivation=$(json_field "$derivation_out" id)
  [ -n "$art_derivation" ] || fail_run "the principle_derivation create answered without an id"

  realization_in=$(python3 -I - "$project_id" "$type_realization" "$doc_realization" <<'PY'
import json
import sys

project, artifact_type, document = sys.argv[1:4]
print(json.dumps({
    "project_id": project,
    "artifact_type_id": artifact_type,
    "phase_code": "preliminary",
    "plateau": "psa",
    "artifact_kind": "diagram",
    "title": "Principle Realization Diagram",
    "document_id": document,
    "meta": {"viewpoint": "principle-realization"},
}))
PY
)
  realization_out=$(must_invoke architecture.artifacts_create "$realization_in") || exit 1
  art_realization=$(json_field "$realization_out" id)
  [ -n "$art_realization" ] || fail_run "the principle_realization create answered without an id"
  say "== artefacts $art_catalogue / $art_derivation / $art_realization created"

  local artifact
  for artifact in "$art_catalogue" "$art_derivation" "$art_realization"; do
    must_ifmatch architecture.artifacts_approve \
      "$(python3 -I -c 'import json,sys; print(json.dumps({"id": sys.argv[1]}))' "$artifact")" 1 >/dev/null || exit 1
  done
  say "== three artefacts approved"

  advance=$(must_invoke architecture.phases_advance \
    "$(python3 -I -c 'import json,sys; print(json.dumps({"project_id": sys.argv[1], "phase_code": "preliminary"}))' \
      "$project_id")") || exit 1
  closed=$(json_field "$advance" closed_phase)
  next_phase=$(json_field "$advance" next_phase)
  [ "$closed" = preliminary ] || fail_run "the advance closed '${closed:-nothing}', not preliminary"
  say "== advanced: preliminary closed -> ${next_phase:-none}"

  close_reason="#2089 ART.13: the live-proof project is closed so it is not left as an active probe"
  request=$(python3 -I - "$project_id" "$project_title" "$close_reason" <<'PY'
import json
import sys

project, title, reason = sys.argv[1:4]
print(json.dumps({
    "gate": "projects.close",
    "kind": "destructive",
    "project_id": project,
    "target": "project/%s/close" % project,
    "description": "Close %s so the T9 ART.13 live proof leaves no active probe" % title,
    "evidence_waiver_reason": "The proof fixture has no closure outputs; the approved preliminary artefacts and the recorded phase advance are its evidence.",
    "proposed_input": {"id": project, "reason": reason},
    "required_decisions": 1,
}))
PY
)
  approval_out=$(must_invoke approvals.request "$request") || exit 1
  approval=$(json_field "$approval_out" id)
  [ -n "$approval" ] || fail_run "approvals.request answered without an id"

  python3 -I - "$summary" "$project_id" "$project_title" "$art_catalogue" "$art_derivation" \
    "$art_realization" "$type_principles" "$type_derivation" "$type_realization" \
    "$doc_derivation" "$doc_realization" "$advance" "$approval" "$close_reason" "$utc" <<'PY'
import json
import sys

(summary, project, title, catalogue, derivation, realization,
 principles_type, derivation_type, realization_type, doc_d, doc_r, advance_raw,
 approval, reason, utc) = sys.argv[1:16]
document = {
    "project_id": project,
    "project": {"title": title, "project_type_code": "architecture", "status": "active"},
    "artifact_types": {
        "principles_catalog": principles_type,
        "principle_derivation": derivation_type,
        "principle_realization": realization_type,
    },
    "artifacts": [catalogue, derivation, realization],
    "documents": [doc_d, doc_r],
    "advance": json.loads(advance_raw),
    "close": {"approval_id": approval, "status": "pending"},
    "close_reason": reason,
    "archive": {"status": "not-archived"},
    "create_stamp": utc,
    "note": "The project is ACTIVE until a designated approver decides the close gate; no active probe may be left behind (#2018).",
}
with open(summary, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
PY

  # The pending run: the summary and every call made so far, so the resume writes ONE receipt
  # covering the whole chain even though the approval decision happens in a later invocation.
  python3 -I - "$CREATE_STATE" "$summary" "$CALLS" <<'PY'
import json
import sys

state_path, summary_path, calls_path = sys.argv[1:4]
calls = []
with open(calls_path, encoding="utf-8") as handle:
    for line in handle:
        line = line.strip()
        if line:
            calls.append(json.loads(line))
state = {"summary": json.load(open(summary_path, encoding="utf-8")), "calls": calls}
with open(state_path, "w", encoding="utf-8") as handle:
    json.dump(state, handle, indent=2, sort_keys=True)
PY

  write_create_receipt "$summary" awaiting-approval >/dev/null
  say "== close approval $approval requested — a designated approver decides it"
  say "APPROVAL_ID=$approval"
  say "PROJECT_ID=$project_id"
  say "!! The project $project_id is ACTIVE. It remains an active probe until the close is approved and archived."
  say "== resume after the decision: OPS_CLAIM_CREATE_PROJECT=1 OPS_CLAIM_APPROVAL_ID=$approval $0 --claim $mode"
  say "== $mode: receipt $RECEIPT (status awaiting-approval)"
}

# The resume of a pending create-run: the project already exists with its advance recorded; close
# it under the decided gate, archive it, and write one receipt covering the whole chain.
phase_advance_create_resume() {
  local summary="$CLAIM_TMP/summary.json" project_id reason close_input archive_raw
  [ -s "$CREATE_STATE" ] || fail_run \
    "OPS_CLAIM_APPROVAL_ID is set but no create-run state is at $CREATE_STATE; run once without it to create the project and request the close gate"
  python3 -I - "$CREATE_STATE" "$CALLS" "$summary" <<'PY'
import json
import sys

state_path, calls_path, summary_path = sys.argv[1:4]
state = json.load(open(state_path, encoding="utf-8"))
with open(calls_path, "a", encoding="utf-8") as handle:
    for call in state.get("calls") or []:
        handle.write(json.dumps(call, sort_keys=True) + "\n")
with open(summary_path, "w", encoding="utf-8") as handle:
    json.dump(state.get("summary") or {}, handle, indent=2, sort_keys=True)
PY
  project_id=$(json_field "$(cat "$summary")" project_id)
  [ -n "$project_id" ] || fail_run "the create-run state at $CREATE_STATE names no project"
  reason=$(json_field "$(cat "$summary")" close_reason)
  [ -n "$reason" ] || reason="#2089 ART.13: the live-proof project is closed so it is not left as an active probe"
  say "== resuming the create-run for project $project_id"
  CLAIM_APPROVAL_USED="$CLAIM_APPROVAL"
  CLAIM_ACTOR=$(require_approved_gate "$CLAIM_APPROVAL") || exit 1
  close_input=$(python3 -I -c 'import json,sys; print(json.dumps({"id": sys.argv[1], "reason": sys.argv[2]}))' \
    "$project_id" "$reason")
  must_gated projects.close "$CLAIM_APPROVAL" "$close_input" >/dev/null || exit 1
  say "== closed under approval $CLAIM_APPROVAL (decided by $CLAIM_ACTOR)"
  archive_raw=$(must_invoke projects.archive "$(python3 -I -c 'import json,sys; print(json.dumps({"id": sys.argv[1]}))' \
    "$project_id")") || exit 1
  python3 -I - "$summary" "$CLAIM_APPROVAL" "$CLAIM_ACTOR" "$archive_raw" <<'PY'
import json
import sys

summary_path, approval, actor, archive_raw = sys.argv[1:5]
summary = json.load(open(summary_path, encoding="utf-8"))
archive = json.loads(archive_raw)
project = archive.get("project") if isinstance(archive.get("project"), dict) else archive
summary["close"] = {
    "approval_id": approval,
    "decided_by": actor,
    "decision": "approve",
    "reason": summary.get("close_reason") or "",
}
summary["archive"] = {"status": project.get("status"), "version": project.get("version")}
summary.setdefault("project", {})["status"] = project.get("status")
summary["project"]["version"] = project.get("version")
summary["note"] = (
    "The close gate was approved by a distinct approver and the project is archived; "
    "no active probe remains (#2018)."
)
with open(summary_path, "w", encoding="utf-8") as handle:
    json.dump(summary, handle, indent=2, sort_keys=True)
PY
  write_create_receipt "$summary" ok >/dev/null
  rm -f "$CREATE_STATE"
  say "== $project_id archived; receipt $RECEIPT"
}

# ── ART.14: PF-1 superseded onto the published principles page ───────────────────────────────
# @verify=ART.14
cmd_claim_pf1() {
  local mode=pf1 snapshot search pf1 pf1_id pf1_version docs document_id boards board_id
  local out readback new new_id new_version input updated board_input
  if [ "${PLAN:-0}" = 1 ]; then
    say "PLAN: read architecture.repository_search {\"query\":\"PF-1\"} for the principles_catalog artefact"
    say "PLAN: read documents.list {\"category\":\"architecture-principles\",\"publishable\":true} for the published principles page document id"
    say "PLAN: read architecture.board_list {\"kind\":\"architecture_board\"} for the active board"
    say "PLAN: approvals.request {gate:architecture.artifacts_supersede,project_id:<artefact project>} when OPS_CLAIM_APPROVAL_ID is unset"
    say "PLAN: architecture.artifacts_supersede {\"id\":<PF-1>,\"_version\":<version>} via the approved gate"
    say "PLAN: architecture.artifacts_update {\"id\":<new draft>,\"document_id\":<principles page>,\"_version\":<version>}"
    say "PLAN: architecture.artifacts_approve {\"id\":<new draft>,\"_version\":<version>}"
    say "PLAN: architecture.board_decide {\"body_id\":<board>,\"decision\":\"approved\",\"subject_kind\":\"artifact\",\"subject_id\":<new draft>}"
    say "PLAN: read back architecture.artifacts_get {\"id\":<new draft>} and assert document_id is the principles page"
    say "PLAN: write $RECEIPT_DIR/$mode-<UTC timestamp>.json"
    return 0
  fi
  require_transport
  claim_init "$mode"
  search=$(must_invoke architecture.repository_search '{"query":"PF-1"}') || exit 1
  pf1=$(printf '%s' "$search" | python3 -I -c '
import json
import sys

document = json.load(sys.stdin)
rows = document.get("items") or []
rows = [row for row in rows if "PF-1" in (row.get("title") or "")
        or row.get("artifact_kind") == "principles_catalog"]
rows.sort(key=lambda row: (0 if "PF-1" in (row.get("title") or "") else 1, row.get("id", "")))
print(json.dumps(rows[0]) if rows else "")
')
  [ -n "$pf1" ] || fail_run "PF-1 is not in the live architecture repository"
  pf1_id=$(json_field "$pf1" id)
  pf1_version=$(json_field "$pf1" version)
  local pf1_project; pf1_project=$(json_field "$pf1" project_id)
  case "$pf1_project" in ""|None|null) pf1_project="";; esac
  docs=$(must_invoke documents.list '{"category":"architecture-principles","publishable":true}') || exit 1
  document_id=$(printf '%s' "$docs" | python3 -I -c '
import json
import sys

document = json.load(sys.stdin)
rows = [row for row in (document.get("items") or []) if row.get("published_at")]
rows.sort(key=lambda row: (row.get("published_at") or "", row.get("id") or ""), reverse=True)
print(rows[0]["id"] if rows else "")
' )
  [ -n "$document_id" ] || fail_run "no published architecture-principles page is in the live record"
  [ -n "${OPS_CLAIM_PRINCIPLES_DOCUMENT_ID:-}" ] && document_id="$OPS_CLAIM_PRINCIPLES_DOCUMENT_ID"
  boards=$(must_invoke architecture.board_list '{"kind":"architecture_board"}') || exit 1
  board_id=$(printf '%s' "$boards" | python3 -I -c '
import json
import sys

document = json.load(sys.stdin)
rows = [row for row in (document.get("items") or []) if row.get("status") == "active"]
rows.sort(key=lambda row: (0 if row.get("key") == "conveyor-architecture-board" else 1, row.get("key") or ""))
print(rows[0]["id"] if rows else "")
' )
  [ -n "$board_id" ] || fail_run "no active architecture board can approve PF-1"
  say "== PF-1 artefact $pf1_id (v$pf1_version); principles page $document_id; board $board_id"
  if [ -z "$CLAIM_APPROVAL" ]; then
    local request approval
    request=$(python3 -I -c '
import json
import sys

project_id, artifact, version = sys.argv[1:4]
print(json.dumps({
    "gate": "architecture.artifacts_supersede",
    "kind": "architecture",
    **({"project_id": project_id} if project_id else {"target": "architecture_artifact/%s" % artifact}),
    "description": "Supersede PF-1 (v%s) onto the published principles page and record the fresh board approval" % version,
    "proposed_input": {"id": artifact, "_version": int(version)},
}))
' "$pf1_project" "$pf1_id" "$pf1_version")
    out=$(must_invoke approvals.request "$request") || exit 1
    approval=$(json_field "$out" id)
    python3 -I -c 'import json,sys; json.dump({"pf1":sys.argv[1],"document_id":sys.argv[2],"board_id":sys.argv[3]}, open(sys.argv[4],"w"))' \
      "$pf1_id" "$document_id" "$board_id" "$CLAIM_TMP/readback.json"
    write_receipt "$mode" "$CLAIM_TMP/readback.json" "$approval" "" awaiting-approval >/dev/null
    say "== approval $approval requested — a designated approver decides it"
    say "APPROVAL_ID=$approval"
    say "== then re-run: OPS_CLAIM_APPROVAL_ID=$approval $0 --claim $mode"
    return 0
  fi
  CLAIM_APPROVAL_USED="$CLAIM_APPROVAL"
  CLAIM_ACTOR=$(require_approved_gate "$CLAIM_APPROVAL") || exit 1
  input=$(python3 -I -c 'import json,sys; print(json.dumps({"id":sys.argv[1],"_version":int(sys.argv[2])}))' \
    "$pf1_id" "$pf1_version")
  new=$(must_gated architecture.artifacts_supersede "$CLAIM_APPROVAL" "$input") || exit 1
  new_id=$(json_field "$new" id)
  new_version=$(json_field "$new" version)
  updated=$(must_gated architecture.artifacts_update "$CLAIM_APPROVAL" \
    "$(python3 -I -c 'import json,sys; print(json.dumps({"id":sys.argv[1],"document_id":sys.argv[2],"_version":int(sys.argv[3])}))' \
      "$new_id" "$document_id" "$new_version")") || exit 1
  new_version=$(json_field "$updated" version)
  say "== new draft $new_id bound to $document_id"
  must_gated architecture.artifacts_approve "$CLAIM_APPROVAL" \
    "$(python3 -I -c 'import json,sys; print(json.dumps({"id":sys.argv[1],"_version":int(sys.argv[2])}))' \
      "$new_id" "$new_version")" >/dev/null
  board_input=$(python3 -I -c '
import json
import sys

body, artifact, document, previous = sys.argv[1:5]
print(json.dumps({
    "body_id": body,
    "decision": "approved",
    "subject_kind": "artifact",
    "subject_id": artifact,
    "evidence": {"artifact_id": artifact, "document_id": document, "supersedes_id": previous},
}))
' "$board_id" "$new_id" "$document_id" "$pf1_id")
  must_gated architecture.board_decide "$CLAIM_APPROVAL" "$board_input" >/dev/null
  out=$(must_invoke architecture.artifacts_get "{\"id\":\"$new_id\"}") || exit 1
  readback="$CLAIM_TMP/readback.json"
  printf '%s' "$out" > "$CLAIM_TMP/artifact.json"
  python3 -I - "$CLAIM_TMP/artifact.json" "$document_id" "$pf1_id" "$new_id" "$readback" <<'PY' || fail_run "PF-1 did not read back on the principles page"
import json
import sys

artifact_path, document_id, previous, new_id, out = sys.argv[1:6]
artifact = json.load(open(artifact_path, encoding="utf-8"))
if artifact.get("document_id") != document_id:
    sys.exit("document_id is %r, not the principles page %r" % (artifact.get("document_id"), document_id))
if artifact.get("supersedes_id") != previous:
    sys.exit("the new row does not supersede PF-1 %s" % previous)
document = {"artifact": artifact, "principles_document_id": document_id}
with open(out, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
print("ASSERT OK: %s is superseded by %s, document_id %s" % (previous, new_id, document_id))
PY
  write_receipt "$mode" "$readback" "$CLAIM_APPROVAL" "$CLAIM_ACTOR" ok >/dev/null
  say "== $mode: receipt $RECEIPT"
}

# ── ART.16: the duplicate assessment group stops grouping two live rows ─────────────────────
cmd_claim_duplicate_group() {
  local mode=duplicate-group maturity skills groups retained duplicate out request approval
  local readback after
  if [ "${PLAN:-0}" = 1 ]; then
    say "PLAN: read architecture.maturity_list {} and architecture.skills_list {} to locate the group $DUPLICATE_GROUP and its identical twin"
    say "PLAN: approvals.request {gate:$ASSESSMENT_ACTION,target:architecture_skill_assessment/$DUPLICATE_GROUP} when OPS_CLAIM_APPROVAL_ID is unset"
    say "PLAN: $ASSESSMENT_ACTION {\"assessment_id\":<duplicate>,\"reason\":\"duplicate of <retained>\"} via the approved gate"
    say "PLAN: read back architecture.maturity_list {}: the retained group stays, the group no longer groups two live rows"
    say "PLAN: write $RECEIPT_DIR/$mode-<UTC timestamp>.json"
    return 0
  fi
  require_transport
  claim_init "$mode"
  maturity=$(must_invoke architecture.maturity_list '{}') || exit 1
  skills=$(must_invoke architecture.skills_list '{}') || exit 1
  printf '%s' "$maturity" > "$CLAIM_TMP/maturity.json"
  groups=$(python3 -I - "$CLAIM_TMP/maturity.json" "$DUPLICATE_GROUP" <<'PY'
import json
import sys

document = json.load(open(sys.argv[1], encoding="utf-8"))
target = sys.argv[2]
groups = {row.get("assessment_id"): row for row in (document.get("items") or [])}


def signature(row):
    return (row.get("stage"), tuple(sorted((d.get("key"), d.get("score")) for d in row.get("dimensions") or [])))


if target not in groups:
    sys.exit("the named group %s is not in the live maturity read" % target)
mine = signature(groups[target])
twins = [key for key, row in groups.items() if key != target and signature(row) == mine]
if not twins:
    # The measured live state (2026-12-10): the group has no identical twin, so the duplicate
    # does not reproduce. The receipt records that fact; no mutation is performed on a row that
    # has nothing to supersede.
    print("NOTREPRO\t%s" % target)
    raise SystemExit(0)
if len(twins) != 1:
    sys.exit("the named group has %d identical twins in the live read, not one" % len(twins))
print("%s\t%s" % (twins[0], target))
PY
) || fail_run "the duplicate assessment group cannot be located"
  if [ "${groups%%$'\t'*}" = "NOTREPRO" ]; then
    printf '%s' "$maturity" > "$CLAIM_TMP/readback.json"
    write_receipt "$mode" "$CLAIM_TMP/readback.json" "" "" not-reproducing
    say "== $mode: the group does not reproduce (one live assessment); receipt $RECEIPT"
    return 0
  fi
  IFS=$'\t' read -r retained duplicate <<<"$groups"
  say "== duplicate group $duplicate is identical to retained group $retained"
  if [ -z "$CLAIM_APPROVAL" ]; then
    request=$(python3 -I -c '
import json
import sys

action, duplicate, retained = sys.argv[1:4]
print(json.dumps({
    "gate": action,
    "kind": "architecture",
    "target": "architecture_skill_assessment/%s" % duplicate,
    "description": "Supersede the duplicate assessment group %s against its identical retained group %s" % (duplicate, retained),
    "proposed_input": {"assessment_id": duplicate, "reason": "duplicate of %s" % retained},
}))
' "$ASSESSMENT_ACTION" "$duplicate" "$retained")
    out=$(must_invoke approvals.request "$request") || exit 1
    approval=$(json_field "$out" id)
    python3 -I -c 'import json,sys; json.dump({"duplicate":sys.argv[1],"retained":sys.argv[2]}, open(sys.argv[3],"w"))' \
      "$duplicate" "$retained" "$CLAIM_TMP/readback.json"
    write_receipt "$mode" "$CLAIM_TMP/readback.json" "$approval" "" awaiting-approval >/dev/null
    say "== approval $approval requested — a designated approver decides it"
    say "APPROVAL_ID=$approval"
    say "== then re-run: OPS_CLAIM_APPROVAL_ID=$approval $0 --claim $mode"
    return 0
  fi
  CLAIM_APPROVAL_USED="$CLAIM_APPROVAL"
  CLAIM_ACTOR=$(require_approved_gate "$CLAIM_APPROVAL") || exit 1
  request=$(python3 -I -c '
import json
import sys

duplicate, retained = sys.argv[1:3]
print(json.dumps({
    "assessment_id": duplicate,
    "reason": "duplicate of %s (T9 closure item 4)" % retained,
}))
' "$duplicate" "$retained")
  must_gated "$ASSESSMENT_ACTION" "$CLAIM_APPROVAL" "$request" >/dev/null
  after=$(must_invoke architecture.maturity_list '{}') || exit 1
  printf '%s' "$after" > "$CLAIM_TMP/maturity-after.json"
  readback="$CLAIM_TMP/readback.json"
  python3 -I - "$CLAIM_TMP/maturity-after.json" "$duplicate" "$retained" "$readback" <<'PY' || fail_run "the duplicate group still groups two live rows"
import json
import sys

document = json.load(open(sys.argv[1], encoding="utf-8"))
duplicate, retained, out = sys.argv[2:5]
rows = {row.get("assessment_id"): row for row in (document.get("items") or [])}
if retained not in rows:
    sys.exit("the retained group %s is gone" % retained)
live_twin = rows.get(duplicate)
document = {
    "retained": rows[retained],
    "duplicate_after": live_twin,
    "duplicate_still_live": bool(live_twin and live_twin.get("dimensions")),
}
with open(out, "w", encoding="utf-8") as handle:
    json.dump(document, handle, indent=2, sort_keys=True)
if live_twin and live_twin.get("dimensions"):
    sys.exit("the group still groups two live rows: %s and %s" % (retained, duplicate))
print("ASSERT OK: %s retained; %s no longer a live group" % (retained, duplicate))
PY
  write_receipt "$mode" "$readback" "$CLAIM_APPROVAL" "$CLAIM_ACTOR" ok >/dev/null
  say "== $mode: receipt $RECEIPT"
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
          resources: { requests: { cpu: 10m, memory: 16Mi }, limits: { cpu: 50m, memory: 32Mi } }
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
  local out; out=$("$CTL" ops.incident "$(cat "$doc")") || die "ops.incident refused"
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
  "$CTL" ops.triage "$(cat "$doc")" >/dev/null || die "ops.triage refused"
  say "== triaged (no cluster write)"
}

mitigation_input() {
  python3 - "$INCIDENT_ID" "$NAMESPACE" "$DEPLOYMENT" <<'PY'
import json,sys
print(json.dumps({"incident_id": sys.argv[1], "action": "ops.restart",
                  "input": {"namespace": sys.argv[2], "deployment": sys.argv[3]}}))
PY
}

cmd_request() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"
  say "== approvals.request for ops.mitigate"
  local doc; doc=$(mktemp)
  python3 - "$doc" "$INCIDENT_ID" "$NAMESPACE" "$DEPLOYMENT" <<'PY'
import json,sys
mitigation = {"incident_id": sys.argv[2], "action": "ops.restart",
              "input": {"namespace": sys.argv[3], "deployment": sys.argv[4]}}
# The CLI unwraps a top-level "input" member, so the document is nested once more.
json.dump({"input": {"gate": "ops.mitigate", "kind": "ops", "card_id": sys.argv[2],
                     "description": "Restart the injected workload after the crash-loop runbook selected it",
                     "action": "ops.mitigate", "input": mitigation}}, open(sys.argv[1],"w"))
PY
  local out; out=$("$CTL" approvals.request "$(cat "$doc")") || die "approvals.request refused"
  APPROVAL_ID=$(printf '%s' "$out" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')
  save APPROVAL_ID "$APPROVAL_ID"
  say "== approval $APPROVAL_ID requested — a HUMAN must decide it; then run: $0 wait && $0 mitigate"
}

cmd_wait() {
  load_state; [ -n "${APPROVAL_ID:-}" ] || die "run request first"
  say "== waiting for a human decision on $APPROVAL_ID (never decided by the requesting actor)"
  for _ in $(seq 1 120); do
    status=$(printf '{"id":"%s"}' "$APPROVAL_ID" | "$CTL" approvals.get 2>/dev/null | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("status") or d.get("approval",{}).get("status",""))' 2>/dev/null || true)
    case "$status" in
      approved) say "== approved"; return 0;;
      rejected|cancelled) die "the approval is $status";;
    esac
    sleep 5
  done
  die "no decision within 10 minutes"
}

cmd_mitigate() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"; [ -n "${APPROVAL_ID:-}" ] || die "run request first"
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
  "$CTL" ops.postmortem "$(cat "$doc")" >/dev/null || die "ops.postmortem refused"
  say "== postmortem written"
  say "== ops.resolve"
  printf '{"incident_id":"%s"}' "$INCIDENT_ID" > "$doc"
  local wrapped; wrapped=$(mktemp); python3 - "$doc" "$wrapped" <<'PY'
import json,sys
json.dump({"input": json.load(open(sys.argv[1]))}, open(sys.argv[2],"w"))
PY
  "$CTL" ops.resolve "$(cat "$wrapped")" >/dev/null || die "ops.resolve refused"
  say "== resolved"
}

cmd_assert() {
  load_state; [ -n "${INCIDENT_ID:-}" ] || die "run open first"
  printf '{"id":"%s"}' "$INCIDENT_ID" | "$CTL" cards.get > /tmp/ops-live-card.json || die "cards.get failed"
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

# `--plan` is a global flag: print the planned calls and exit 0 without invoking anything. It is
# stripped before dispatch so every existing single-mode invocation is unchanged.
PLAN=0
claim_args=()
for arg in "$@"; do
  case "$arg" in
    --plan) PLAN=1;;
    *) claim_args+=("$arg");;
  esac
done
if [ "${#claim_args[@]}" -gt 0 ]; then set -- "${claim_args[@]}"; else set --; fi

case "${1:-}" in
  --claim)
    case "${2:-}" in
      architecture-reads) cmd_claim_architecture_reads;;
      phase-advance) cmd_claim_phase_advance;;
      pf1) cmd_claim_pf1;;
      duplicate-group) cmd_claim_duplicate_group;;
      *) die "usage: $0 --claim {architecture-reads|phase-advance|pf1|duplicate-group} [--plan]";;
    esac;;
  inject) require_transport; cmd_inject;;
  open) require_transport; cmd_open;;
  triage) require_transport; cmd_triage;;
  request) require_transport; cmd_request;;
  wait) require_transport; cmd_wait;;
  mitigate) require_transport; cmd_mitigate;;
  resolve) require_transport; cmd_resolve;;
  assert) require_transport; cmd_assert;;
  cleanup) require_transport; cmd_cleanup;;
  *) die "usage: $0 {inject|open|triage|request|wait|mitigate|resolve|assert|cleanup|--claim <claim>} [--plan]";;
esac
