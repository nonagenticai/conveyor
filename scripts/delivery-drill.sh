#!/usr/bin/env bash
# C1 live delivery drill — the first live run of the `delivery` run executor on the deployed
# conveyor (ADR 0043 / ADR 0044; status overview 2026-12-27 §2.1 C1).
#
# The executor (crates/actions/src/executor/delivery.rs) drives one bound work-package run through
# the external `coding` service and the GitHub gateway, every call through the action registry:
#   1 coding_workspaces.create   workspace seeded from project/<KEY>
#   2 coding_jobs.create (check) 3 coding_jobs.get
#   4 coding_jobs.create (test)  5 coding_jobs.get   (carries the run's scenario_keys plan)
#   6 github.pulls_create         PR from the development lane to project/<KEY>
#   7 development_projects.record_step (branch)
#   8 development_projects.record_step (pull_request, verified against synced GitHub facts)
#   9 development_projects.record_step (ci — GitHub's check runs at the PR head, required checks)
#  10 development_projects.review      human gate: run parks waiting_approval
#  11 development_projects.merge_gate  human gate: run parks again
#  12 github.pulls_merge               squash, pinned to the head sha
#  13 development_projects.record_step (merge)
#  14 delivery.receipt                  then the run finishes succeeded
#
# Two scratch projects carry two work packages (development_project is 1:1 with project and
# development_step is one row per step, so one chartered project carries one work package):
#   WP-pass  key DELIVERY-DRILL-PASS  -> run succeeds through both human gates
#   WP-fail  key DELIVERY-DRILL-FAIL  -> the lane head carries a failing test; the run fails at
#                                        step 9 `delivery_ci_red` and never reaches a merge
#
# Every step is one action through the operator transport (the worker pod: `run.execute` is
# driven by deploy/conveyor-worker). Nothing here writes SQL. The two human decisions
# (approvals.decide) go over HTTP with a human user token: the admin CLI records actor_kind
# `service`, which the decision writer refuses `403 human_only_gate`.
#
# The runbook is docs/plans/delivery-drill-c1.md.
#
# Usage:
#   scripts/delivery-drill.sh preflight     # read-only readiness: actions, release grants, repo, gate set
#   scripts/delivery-drill.sh prepare       # secret, repository registration, gate-set change request
#   scripts/delivery-drill.sh gates         # human-decide the setup gates; charter, cards, specs, binding
#   scripts/delivery-drill.sh lanes         # print the scratch repository's branch commands (operator git)
#   scripts/delivery-drill.sh pass-start    # runs.create for the WP-pass card
#   scripts/delivery-drill.sh wait [pass|fail]   # bounded poll of runs.get until parked/terminal
#   scripts/delivery-drill.sh approve [pass|fail] # decide the pending development gate (HTTP, human)
#   scripts/delivery-drill.sh fail-start    # runs.create for the WP-fail card
#   scripts/delivery-drill.sh assert        # read both runs back and assert the postconditions
#   scripts/delivery-drill.sh cleanup       # retire binding, delete secret/repository, mark projects, rm state
#   scripts/delivery-drill.sh --self-test   # offline fixtures: state machine, refusals, postconditions
#
# Environment (the live path needs all of the first block; --self-test needs none of it):
#   CONVEYOR_SSH_KEY, CONVEYOR_HOST       operator transport (never committed; see the conveyor-api skill)
#   CONVEYOR_NAMESPACE (conveyor)         namespace of the worker pod
#   CONVEYOR_DEPLOY (deploy/conveyor-worker)  the deployment carrying the cluster SA token
#   APPROVER_TOKEN                        human user token for approvals.decide over HTTP
#   CONVEYOR_API (https://conveyor.nonagentic.ai)
#   DRILL_REPO (owner/name)               the GitHub repository (a NEW repo needs the owner's yes)
#   DRILL_CHECK                           the required check name in the repository's dev.gate_set
#   DRILL_IMPLEMENTER_ID                  a tenant member uuid: the development project's implementer
#   DRILL_GITHUB_CREDENTIAL_FILE          path to the GitHub credential (a PAT or the App JSON)
#   DRILL_KEY_PASS / DRILL_KEY_FAIL       project keys (DELIVERY-DRILL-PASS / DELIVERY-DRILL-FAIL)
#   DRILL_LANE_PASS / DRILL_LANE_FAIL     development lanes (wp/<KEY>-1d8b9fcb-delivery)
#   DRILL_BINDING_JOB (backend_engineer)  the seeded delivery job whose release is bound
#   DRILL_CARD_TYPE (development_feature_new)  a seeded card type; the WBS link makes it a work package
#   DRILL_CAPABILITY (development)        capability code for the binding
#   DRILL_KEEP_REPOSITORY (0)             set 1 on the existing-repository fallback (do not delete it)
#   DRILL_WAIT_SECONDS (600), DRILL_POLL_SECONDS (15), STATE (/tmp/delivery-drill.state)
set -uo pipefail

TENANT=${TENANT:-nonagentic}
CONVEYOR_NAMESPACE=${CONVEYOR_NAMESPACE:-conveyor}
CONVEYOR_DEPLOY=${CONVEYOR_DEPLOY:-deploy/conveyor-worker}
CONVEYOR_API=${CONVEYOR_API:-https://conveyor.nonagentic.ai}
STATE=${STATE:-/tmp/delivery-drill.state}
DRILL_KEY_PASS=${DRILL_KEY_PASS:-DELIVERY-DRILL-PASS}
DRILL_KEY_FAIL=${DRILL_KEY_FAIL:-DELIVERY-DRILL-FAIL}
DRILL_LANE_PASS=${DRILL_LANE_PASS:-wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery}
DRILL_LANE_FAIL=${DRILL_LANE_FAIL:-wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery}
DRILL_BINDING_JOB=${DRILL_BINDING_JOB:-backend_engineer}
DRILL_CARD_TYPE=${DRILL_CARD_TYPE:-development_feature_new}
DRILL_CAPABILITY=${DRILL_CAPABILITY:-development}
DRILL_SECRET_NAME=${DRILL_SECRET_NAME:-github.delivery-drill}
DRILL_ACCEPTANCE=${DRILL_ACCEPTANCE:-true}
DRILL_WAIT_SECONDS=${DRILL_WAIT_SECONDS:-600}
DRILL_POLL_SECONDS=${DRILL_POLL_SECONDS:-15}
DRILL_KEEP_REPOSITORY=${DRILL_KEEP_REPOSITORY:-0}
: "${CONVEYOR_SSH_KEY:=}"
: "${CONVEYOR_HOST:=}"
: "${CONVEYOR_LOCAL_BIN:=}"
: "${APPROVER_TOKEN:=}"
: "${DRILL_REPO:=}"
: "${DRILL_CHECK:=}"
: "${DRILL_IMPLEMENTER_ID:=}"
: "${DRILL_GITHUB_CREDENTIAL_FILE:=}"
: "${DRILL_STUB_DIR:=}"

say() { printf '%s\n' "$*"; }
die() { say "FAILED: $*" >&2; exit 1; }

# --------------------------------------------------------------------------- state

state_get() {
  [ -f "$STATE" ] || return 0
  grep -m1 "^$1=" "$STATE" 2>/dev/null | cut -d= -f2- || true
}
state_set() { # KEY VALUE
  local key="$1" value="$2" tmp
  tmp=$(mktemp)
  if [ -f "$STATE" ]; then grep -v "^$key=" "$STATE" > "$tmp" 2>/dev/null || true; fi
  printf '%s=%s\n' "$key" "$value" >> "$tmp"
  mv "$tmp" "$STATE"
}
need() { # KEY — print the state value or refuse
  local value
  value=$(state_get "$1")
  [ -n "$value" ] || die "state has no $1 — run the earlier step first (see: $0 --help)"
  printf '%s' "$value"
}

# --------------------------------------------------------------------------- transport

require_transport() {
  if [ -n "$DRILL_STUB_DIR" ] || [ -n "$CONVEYOR_LOCAL_BIN" ]; then return 0; fi
  [ -n "$CONVEYOR_SSH_KEY" ] || die "CONVEYOR_SSH_KEY is unset (the operator key; see the conveyor-api skill)"
  [ -n "$CONVEYOR_HOST" ] || die "CONVEYOR_HOST is unset (user@host; see the conveyor-api skill)"
}

# The offline stub transport (--self-test only). Reads fixtures from DRILL_STUB_DIR: the key is
# the action name plus its identifying input field (id / card_id / gate / status), and a
# `<key>.<n>.json` sequence returns one fixture per call, falling back to the last written.
stub_call() { # action wrapped-json
  python3 -I - "$DRILL_STUB_DIR" "$1" "$2" <<'PY'
import json, os, sys

d, action, wrapped = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    doc = json.loads(wrapped) if wrapped.strip() else {}
except Exception:
    doc = {}
inner = doc.get("input", doc) if isinstance(doc, dict) else doc
with open(os.path.join(d, "calls.log"), "a", encoding="utf-8") as fh:
    fh.write(action + "\t" + json.dumps(inner, sort_keys=True) + "\n")

safe = action.replace(".", "_")
key = safe
if isinstance(inner, dict):
    for field in ("id", "card_id", "development_project_id", "repository_id", "approval_id", "job_id", "capability_id"):
        if inner.get(field):
            key = safe + "_" + str(inner[field]).replace("/", "_")
            break
    else:
        if action == "approvals.request" and inner.get("gate"):
            key = safe + "_" + str(inner["gate"]).replace(".", "_")
        elif action == "approvals.list":
            if inner.get("run_id"):
                key = safe + "_run_" + str(inner["run_id"])
            elif inner.get("status"):
                key = safe + "_status_" + str(inner["status"])

seqp = os.path.join(d, ".seq." + key.replace("/", "_"))
n = 0
if os.path.exists(seqp):
    try:
        n = int(open(seqp, encoding="utf-8").read().strip() or "0")
    except Exception:
        n = 0
n += 1
open(seqp, "w", encoding="utf-8").write(str(n))
chosen = None
for i in range(n, 0, -1):
    cand = os.path.join(d, "%s.%d.json" % (key, i))
    if os.path.exists(cand):
        chosen = cand
        break
if chosen is None:
    cand = os.path.join(d, key + ".json")
    if os.path.exists(cand):
        chosen = cand
if chosen is None:
    sys.stderr.write("stub: no fixture for %s (key %s, call %d)\n" % (action, key, n))
    sys.exit(3)
sys.stdout.write(open(chosen, encoding="utf-8").read())
PY
}

# One action through the operator transport (the worker pod's admin CLI).
ctl() { # action [document] — the document defaults to stdin
  local action="$1" doc="${2:-}" input
  if [ -z "$doc" ]; then doc=$(cat); fi
  # The CLI unwraps a top-level `input` member, so the action's input document is wrapped once
  # here. (An action whose own input has an `input` member — approvals.request — keeps it.)
  input=$(printf '%s' "$doc" | python3 -I -c 'import json,sys; d=json.load(sys.stdin); print(json.dumps({"input": d}))') \
    || die "invalid JSON input for $action"
  if [ -n "$DRILL_STUB_DIR" ]; then
    stub_call "$action" "$input"
    return $?
  fi
  if [ -n "$CONVEYOR_LOCAL_BIN" ]; then
    "$CONVEYOR_LOCAL_BIN" admin action invoke --tenant "$TENANT" --name "$action" --input /dev/stdin <<<"$input"
    return $?
  fi
  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n ${CONVEYOR_NAMESPACE} exec -i ${CONVEYOR_DEPLOY} -- conveyor admin action invoke --tenant $TENANT --name $action --input /dev/stdin" \
    <<<"$input"
}

# A gated invoke (a destructive action, or a change gate) naming the approved approval id.
ctl_gated() { # action approval_id [document]
  local action="$1" approval="$2" doc="${3:-}" input
  [ -n "$approval" ] || die "ctl_gated: an approval id is required for $action"
  if [ -z "$doc" ]; then doc=$(cat); fi
  input=$(printf '%s' "$doc" | python3 -I -c 'import json,sys; d=json.load(sys.stdin); print(json.dumps({"input": d}))') \
    || die "invalid JSON input for $action"
  if [ -n "$DRILL_STUB_DIR" ]; then
    stub_call "$action" "$input"
    return $?
  fi
  if [ -n "$CONVEYOR_LOCAL_BIN" ]; then
    "$CONVEYOR_LOCAL_BIN" admin action invoke --tenant "$TENANT" --name "$action" \
      --input /dev/stdin --approval-id "$approval" <<<"$input"
    return $?
  fi
  ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n "${CONVEYOR_NAMESPACE}" \
    exec -i "${CONVEYOR_DEPLOY}" -- \
    conveyor admin action invoke --tenant "$TENANT" --name "$action" \
    --input /dev/stdin --approval-id "$approval" <<<"$input"
}

# A human decision: HTTP approvals.decide with the approver's user token (actor_kind=user). The
# admin CLI records actor_kind=service and the decision writer refuses it human_only_gate.
decide() { # approval_id [decision] [note]
  local approval_id="$1" decision="${2:-approve}" note="${3:-delivery drill C1}"
  [ -n "$approval_id" ] || die "decide: an approval id is required"
  local body
  body=$(python3 -I - "$approval_id" "$decision" "$note" <<'PY'
import json, sys
print(json.dumps({"input": {"approval_id": sys.argv[1], "decision": sys.argv[2], "note": sys.argv[3]}}))
PY
)
  if [ -n "$DRILL_STUB_DIR" ]; then
    stub_call approvals.decide "$body"
    return $?
  fi
  [ -n "$APPROVER_TOKEN" ] || die "APPROVER_TOKEN is unset (a human user token for the approver; the admin CLI records actor_kind=service and is refused human_only_gate)"
  curl -fsS -X POST "$CONVEYOR_API/api/actions/approvals.decide/invocations" \
    -H "Authorization: Bearer $APPROVER_TOKEN" -H 'content-type: application/json' -d "$body"
}

# A dotted-path read of a JSON document on stdin (empty output when absent).
jfield() { # dotted.path — JSON on stdin
  python3 -I -c '
import json, sys
path = sys.argv[1]
try:
    cur = json.load(sys.stdin)
except Exception:
    sys.exit(1)
for part in path.split("."):
    if part == "":
        continue
    if isinstance(cur, list):
        try:
            cur = cur[int(part)]
        except Exception:
            cur = None
    elif isinstance(cur, dict):
        cur = cur.get(part)
    else:
        cur = None
    if cur is None:
        break
if cur is None:
    print("")
elif isinstance(cur, (dict, list)):
    print(json.dumps(cur))
else:
    print(cur)
' "$1"
}

json_doc() { # python expression on argv: prints one JSON document
  python3 -I - "$@" <<'PY'
import json, sys
args = sys.argv[1:]
# Each argument is key=value; value is parsed as JSON when it parses, else kept as a string.
out = {}
for arg in args:
    key, _, raw = arg.partition("=")
    try:
        out[key] = json.loads(raw)
    except Exception:
        out[key] = raw
print(json.dumps(out))
PY
}

# --------------------------------------------------------------------------- preflight

cmd_preflight() {
  require_transport
  local fails=0 missing=""
  ok() { say "PASS $*"; }
  bad() { say "FAIL $*"; fails=$((fails + 1)); }
  say "== preflight: the delivery chain's actions, the seeded release, the repository, the scratch projects"

  local action
  for action in coding_workspaces.create coding_jobs.create coding_jobs.get \
                github.pulls_create github.pulls_merge \
                development_projects.record_step development_projects.sync_github \
                development_projects.review development_projects.merge_gate; do
    if printf '{"name":"%s"}' "$action" | ctl actions.describe >/dev/null 2>&1; then :; else
      missing="$missing $action"
    fi
  done
  if [ -z "$missing" ]; then ok "chain actions registered"; else
    bad "actions missing from the registry:$missing (is the C1 image deployed?)"
  fi

  local jobs release_out release_snapshot grants_problem
  if jobs=$(printf '{"code":"%s","limit":50}' "$DRILL_BINDING_JOB" | ctl job_catalogue.list 2>/dev/null); then
    local job_id; job_id=$(printf '%s' "$jobs" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("key") == sys.argv[1]:
        print(item.get("id", "")); break
' "$DRILL_BINDING_JOB")
    if [ -z "$job_id" ]; then
      bad "no catalogue job with key $DRILL_BINDING_JOB"
    else
      ok "catalogue job $DRILL_BINDING_JOB = $job_id"
      release_out=$(printf '{"job_id":"%s"}' "$job_id" | ctl job_releases.list 2>/dev/null) || release_out=""
      grants_problem=$(printf '%s' "$release_out" | python3 -I -c '
import json, sys
need = [("coding.workspace_create", "write"), ("coding.jobs_create", "write"),
        ("coding.jobs_get", "read"), ("github.pulls_create", "write"),
        ("github.pulls_merge", "write")]
rank = {"read": 0, "write": 1, "spend": 2, "destructive": 3}
try:
    rows = json.load(sys.stdin)
except Exception:
    rows = []
if isinstance(rows, dict):
    rows = rows.get("items", [])
published = [r for r in rows if r.get("status") == "published"]
if not published:
    print("no published release for the job — publish one: job_releases.publish {job_id}")
    sys.exit(0)
rel = published[0]
anatomy = (rel.get("release_snapshot") or {}).get("anatomy") or {}
problems = []
if anatomy.get("executor_kind") != "delivery":
    problems.append("executor_kind is %r, not delivery (update the job definition from seed/organisation.json and publish a release)" % anatomy.get("executor_kind"))
if not anatomy.get("grants_declared"):
    problems.append("the anatomy declares no grants")
grants = {}
for g in anatomy.get("grants") or []:
    if g.get("enabled", True):
        grants[g.get("op")] = g.get("max_side_effect", "read")
for op, effect in need:
    got = grants.get(op)
    if got is None:
        problems.append("grant missing: %s (%s)" % (op, effect))
    elif rank.get(got, -1) < rank[effect]:
        problems.append("grant %s is %s, needs %s" % (op, got, effect))
print("; ".join(problems))
' 2>/dev/null)
      if [ -z "$grants_problem" ]; then
        ok "release anatomy declares executor_kind delivery and the five grants"
      else
        bad "release anatomy: $grants_problem"
      fi
    fi
  else
    bad "job_catalogue.list failed"
  fi

  if [ -z "$DRILL_REPO" ]; then
    bad "DRILL_REPO is unset (owner/name; the owner question is in docs/plans/delivery-drill-c1.md §0.5)"
  else
    local repos repo_id repo_out gate_out
    repos=$(printf '{}' | ctl repositories.list 2>/dev/null) || repos=""
    repo_id=$(printf '%s' "$repos" | python3 -I -c '
import json, sys
want = sys.argv[1].strip().lower()
try:
    d = json.load(sys.stdin)
except Exception:
    d = {}
for item in (d.get("items") or []):
    url = (item.get("url") or "").lower().rstrip("/")
    if url == "https://github.com/" + want or url == want:
        print(item.get("id", "")); break
' "$DRILL_REPO")
    if [ -z "$repo_id" ]; then
      bad "repository $DRILL_REPO is not registered — run prepare"
    else
      ok "repository $DRILL_REPO registered = $repo_id"
      if gate_out=$(printf '{"repository_id":"%s"}' "$repo_id" | ctl dev.gate_set_get 2>/dev/null); then
        local checks; checks=$(printf '%s' "$gate_out" | jfield required_checks)
        if [ -n "$DRILL_CHECK" ]; then
          if printf '%s' "$gate_out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
checks = d.get("required_checks") or []
sys.exit(0 if sys.argv[1] in checks else 1)
' "$DRILL_CHECK"; then
            ok "dev.gate_set requires $DRILL_CHECK"
          else
            bad "dev.gate_set does not require $DRILL_CHECK (set it with dev.gate_set_set behind its change gate, before chartering on a new repository)"
          fi
        else
          say "INFO DRILL_CHECK is unset; the gate set reads required_checks=$checks"
        fi
      else
        bad "dev.gate_set_get failed for repository $repo_id"
      fi
    fi
  fi

  say "INFO scratch project keys: $DRILL_KEY_PASS, $DRILL_KEY_FAIL (a replay of development_projects.charter with the same key and charter returns the existing row; a mismatched charter answers 409 charter_mismatch)"

  if [ "$fails" -ne 0 ]; then say "preflight: $fails FAIL(s)"; return 1; fi
  say "preflight: PASS"
}

# --------------------------------------------------------------------------- prepare

cmd_prepare() {
  require_transport
  [ -n "$DRILL_REPO" ] || die "DRILL_REPO is unset (owner/name of the GitHub repository)"
  [ -n "$DRILL_CHECK" ] || die "DRILL_CHECK is unset (the required check name for the repository's dev.gate_set)"
  [ -n "$DRILL_IMPLEMENTER_ID" ] || die "DRILL_IMPLEMENTER_ID is unset (a tenant member uuid: the development project's implementer)"
  [ -n "$DRILL_GITHUB_CREDENTIAL_FILE" ] || die "DRILL_GITHUB_CREDENTIAL_FILE is unset (path to the GitHub credential)"
  [ -f "$DRILL_GITHUB_CREDENTIAL_FILE" ] || die "DRILL_GITHUB_CREDENTIAL_FILE: no such file: $DRILL_GITHUB_CREDENTIAL_FILE"
  [ -z "$(state_get SECRET_ID)" ] || die "state already holds SECRET_ID $(state_get SECRET_ID) — cleanup or use a fresh STATE"
  state_set REPO "$DRILL_REPO"

  say "== secrets.create ($DRILL_SECRET_NAME)"
  local secret_doc out secret_id
  secret_doc=$(python3 -I - "$DRILL_SECRET_NAME" "$DRILL_GITHUB_CREDENTIAL_FILE" <<'PY'
import json, sys
value = open(sys.argv[2], encoding="utf-8").read().strip()
print(json.dumps({"name": sys.argv[1], "value": value, "scope": "tenant"}))
PY
)
  out=$(printf '%s' "$secret_doc" | ctl secrets.create) || die "secrets.create refused"
  secret_id=$(printf '%s' "$out" | jfield id)
  [ -n "$secret_id" ] || die "secrets.create answered without an id"
  state_set SECRET_ID "$secret_id"
  say "== secret $secret_id"

  say "== repositories.create (https://github.com/$DRILL_REPO)"
  local repo_doc repo_out repo_id
  repo_doc=$(json_doc provider=github "url=https://github.com/$DRILL_REPO" default_branch=main "credential_secret_id=\"$secret_id\"")
  if repo_out=$(printf '%s' "$repo_doc" | ctl repositories.create 2>/dev/null); then
    repo_id=$(printf '%s' "$repo_out" | jfield id)
    state_set REPO_ID "$repo_id"
    say "== repository $repo_id"
  else
    # Existing-repository fallback: a registered repository for the same URL is reused.
    repo_out=$(printf '{}' | ctl repositories.list) || die "repositories.list failed"
    repo_id=$(printf '%s' "$repo_out" | python3 -I -c '
import json, sys
want = sys.argv[1].strip().lower()
d = json.load(sys.stdin)
for item in (d.get("items") or []):
    url = (item.get("url") or "").lower().rstrip("/")
    if url == "https://github.com/" + want or url == want:
        print(item.get("id", "")); break
' "$DRILL_REPO")
    [ -n "$repo_id" ] || die "repositories.create refused and no existing repository matches $DRILL_REPO"
    state_set REPO_ID "$repo_id"
    state_set DRILL_REPO_EXISTING 1
    say "== existing repository $repo_id reused (the repository row is shared; cleanup keeps it)"
  fi

  say "== approvals.request for dev.gate_set_set"
  local gate_input gate_doc gate_out approval_id
  gate_input=$(json_doc "repository_id=\"$repo_id\"" protected_paths='[]' "required_checks=[\"$DRILL_CHECK\"]" auto_merge=false)
  gate_doc=$(python3 -I - "$gate_input" <<'PY'
import json, sys
gate_input = json.loads(sys.argv[1])
print(json.dumps({
    "gate": "dev.gate_set_set",
    "kind": "development",
    "action": "dev.gate_set_set",
    "input": gate_input,
    "description": "Delivery drill C1: record the repository gate set (required checks: %s)" % ", ".join(gate_input["required_checks"]),
}))
PY
)
  gate_out=$(printf '%s' "$gate_doc" | ctl approvals.request) || die "approvals.request refused for dev.gate_set_set"
  approval_id=$(printf '%s' "$gate_out" | jfield id)
  [ -n "$approval_id" ] || die "approvals.request answered without an id"
  state_set GATESET_APPROVAL_ID "$approval_id"
  state_set GATESET_INPUT "$gate_input"
  say "== pending dev.gate_set_set gate $approval_id — a human decides it next: $0 gates"
}

# --------------------------------------------------------------------------- gates

charter_project() { # key lane label -> saves DEV_<label>, PROJECT_<label>, BOARD_<label>, INTAKE_<label>
  local key="$1" lane="$2" label="$3" title="Delivery drill C1 — $3" out dev_id project_id
  say "== development_projects.charter ($key, lane $lane)"
  out=$(json_doc title="$title" "key=$key" "repo=$DRILL_REPO" "lane=$lane" \
    "implementer_id=\"$DRILL_IMPLEMENTER_ID\"" "acceptance_command=\"$DRILL_ACCEPTANCE\"" \
    'gate_set=["review","merge","deploy"]' | ctl development_projects.charter) \
    || die "development_projects.charter refused for $key"
  dev_id=$(printf '%s' "$out" | jfield id)
  project_id=$(printf '%s' "$out" | jfield project_id)
  [ -n "$dev_id" ] && [ -n "$project_id" ] || die "development_projects.charter answered without id/project_id"
  state_set "DEV_$label" "$dev_id"
  state_set "PROJECT_$label" "$project_id"
  state_set "KEY_$label" "$key"
  state_set "LANE_$label" "$lane"
  say "== development project $dev_id on project $project_id"

  local view board_id boards_count
  view=$(printf '{"id":"%s"}' "$project_id" | ctl projects.get) || die "projects.get failed for $project_id"
  board_id=$(printf '%s' "$view" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
boards = d.get("boards") or []
print(boards[0].get("id", "") if boards else "")
')
  boards_count=$(printf '%s' "$view" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
print(len(d.get("boards") or []))
')
  if [ -z "$board_id" ]; then
    die "project $key has no board (boards: []) — development_projects.charter does not create one; see docs/plans/delivery-drill-c1.md §0.6 (the delivery card must sit on a board of the chartered project)"
  fi
  state_set "BOARD_$label" "$board_id"
  local board_view intake
  board_view=$(printf '{"id":"%s"}' "$board_id" | ctl boards.get) || die "boards.get failed for $board_id"
  intake=$(printf '%s' "$board_view" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for row in d.get("lists") or []:
    lst = row.get("list") or {}
    if lst.get("kind") == "intake":
        print(lst.get("id", "")); break
')
  [ -n "$intake" ] || die "board $board_id has no intake lane"
  state_set "INTAKE_$label" "$intake"
  say "== board $board_id ($boards_count board(s)), intake lane $intake"
}

card_and_spec() { # label card_name feature verify_key
  local label="$1" card_name="$2" feature="$3" verify_key="$4"
  local board intake card_out card_id
  board=$(need "BOARD_$label") || exit 1
  intake=$(need "INTAKE_$label") || exit 1
  say "== cards.create ($card_name)"
  card_out=$(json_doc "board_id=\"$board\"" "list_id=\"$intake\"" "name=$card_name" "card_type_code=$DRILL_CARD_TYPE" \
    | ctl cards.create) || die "cards.create refused for $card_name"
  card_id=$(printf '%s' "$card_out" | jfield id)
  [ -n "$card_id" ] || die "cards.create answered without an id"
  state_set "CARD_$label" "$card_id"

  local project_id; project_id=$(need "PROJECT_$label") || exit 1
  say "== wbs.create work_package node for card $card_id"
  printf '%s' "$(json_doc "project_id=\"$project_id\"" kind=work_package "card_id=\"$card_id\"" "title=$card_name")" \
    | ctl wbs.create >/dev/null || die "wbs.create refused for card $card_id"

  say "== cards.spec_put ($card_id, @verify=$verify_key)"
  local dor='{"independent":{"met":true,"evidence":"no blocked-by link"},"negotiable":{"met":true,"evidence":"outcome fixed; approach settled at delivery"},"valuable":{"met":true,"evidence":"the story so-that names the benefit"},"estimable":{"met":true,"evidence":"baseline and every file are named"},"small":{"met":true,"evidence":"one work package, one run"},"testable":{"met":true,"evidence":"every scenario carries @verify"}}'
  local spec_doc
  spec_doc=$(python3 -I - "$card_id" "$feature" "$dor" <<'PY'
import json, sys
print(json.dumps({
    "card_id": sys.argv[1],
    "story_persona": "a delivery team",
    "story_action": "the work package to carry its acceptance",
    "story_benefit": "done is judged per scenario, not by a checkbox",
    "feature": sys.argv[2],
    "dor": json.loads(sys.argv[3]),
}))
PY
)
  printf '%s' "$spec_doc" | ctl cards.spec_put >/dev/null || die "cards.spec_put refused for $card_id"

  local spec_out scenario_key
  spec_out=$(printf '{"card_id":"%s"}' "$card_id" | ctl cards.spec_get) || die "cards.spec_get failed for $card_id"
  scenario_key=$(printf '%s' "$spec_out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
scenarios = d.get("scenarios") or []
print(scenarios[0].get("key", "") if scenarios else "")
')
  [ -n "$scenario_key" ] || die "cards.spec_get for $card_id returned no scenario key"
  state_set "SCENARIO_$label" "$scenario_key"
  local spec_version
  spec_version=$(printf '%s' "$spec_out" | jfield spec.version)
  [ -n "$spec_version" ] || die "cards.spec_get for $card_id returned no spec version"
  state_set "SPEC_$label" "$spec_version"
  say "== card $card_id: scenario key $scenario_key (spec version $spec_version)"
}

cmd_gates() {
  require_transport
  local gateset_approval gateset_input repo_id
  gateset_approval=$(need GATESET_APPROVAL_ID) || exit 1
  gateset_input=$(need GATESET_INPUT) || exit 1
  repo_id=$(need REPO_ID) || exit 1

  say "== approvals.decide $gateset_approval (dev.gate_set_set change gate, human)"
  decide "$gateset_approval" approve "delivery drill C1: approve the repository gate set change" >/dev/null \
    || die "approvals.decide failed for $gateset_approval"
  say "== dev.gate_set_set under $gateset_approval"
  printf '%s' "$gateset_input" | ctl_gated dev.gate_set_set "$gateset_approval" >/dev/null \
    || die "dev.gate_set_set refused (a service principal is refused gate_set_immutable once a development project delivers through the repository)"
  local gate_out
  gate_out=$(printf '{"repository_id":"%s"}' "$repo_id" | ctl dev.gate_set_get) || die "dev.gate_set_get failed"
  printf '%s' "$gate_out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
checks = d.get("required_checks") or []
if not d.get("configured") or sys.argv[1] not in checks:
    sys.stderr.write("dev.gate_set_get: configured=%r required_checks=%r\n" % (d.get("configured"), checks))
    sys.exit(1)
' "$DRILL_CHECK" || die "dev.gate_set_get did not read back $DRILL_CHECK"
  say "== gate set configured: required_checks includes $DRILL_CHECK"

  charter_project "$DRILL_KEY_PASS" "$DRILL_LANE_PASS" PASS
  charter_project "$DRILL_KEY_FAIL" "$DRILL_LANE_FAIL" FAIL

  card_and_spec PASS "Delivery drill C1 — WP-pass" \
"Feature: the delivery drill work package
  @verify=C1-PASS
  Scenario: the delivery chain delivers a passing work package
    Given a work package card with an INVEST spec
    When the delivery executor runs the chain
    Then the pull request is merged and the receipt is written
" C1-PASS
  card_and_spec FAIL "Delivery drill C1 — WP-fail" \
"Feature: the delivery drill failing-test work package
  @verify=C1-FAIL
  Scenario: a failing test on the lane stops the merge
    Given a work package card whose lane carries a failing test
    When the delivery executor runs the chain
    Then the run fails delivery_ci_red and the pull request stays open
" C1-FAIL

  # The seeded delivery release: find the job, its newest published release, the capability agent.
  local jobs job_id releases release_id release_hash cap_id agent_id binding_out binding_id binding_version
  jobs=$(printf '{"code":"%s","limit":50}' "$DRILL_BINDING_JOB" | ctl job_catalogue.list) || die "job_catalogue.list failed"
  job_id=$(printf '%s' "$jobs" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("key") == sys.argv[1]:
        print(item.get("id", "")); break
' "$DRILL_BINDING_JOB")
  [ -n "$job_id" ] || die "no catalogue job with key $DRILL_BINDING_JOB"
  releases=$(printf '{"job_id":"%s"}' "$job_id" | ctl job_releases.list) || die "job_releases.list failed"
  release_id=$(printf '%s' "$releases" | python3 -I -c '
import json, sys
rows = json.load(sys.stdin)
if isinstance(rows, dict): rows = rows.get("items", [])
pub = [r for r in rows if r.get("status") == "published"]
print(pub[0].get("id", "") if pub else "")
')
  release_hash=$(printf '%s' "$releases" | python3 -I -c '
import json, sys
rows = json.load(sys.stdin)
if isinstance(rows, dict): rows = rows.get("items", [])
pub = [r for r in rows if r.get("status") == "published"]
print(pub[0].get("release_hash", "") if pub else "")
')
  [ -n "$release_id" ] || die "no published release for job $DRILL_BINDING_JOB — publish one (job_releases.publish)"
  state_set JOB_ID "$job_id"; state_set RELEASE_ID "$release_id"; state_set RELEASE_HASH "$release_hash"

  local caps
  caps=$(printf '{}' | ctl capabilities.list) || die "capabilities.list failed"
  cap_id=$(printf '%s' "$caps" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("code") == sys.argv[1] and item.get("status") == "active":
        print(item.get("id", "")); break
' "$DRILL_CAPABILITY")
  [ -n "$cap_id" ] || die "no active capability with code $DRILL_CAPABILITY"
  local agents
  agents=$(printf '{"capability_id":"%s"}' "$cap_id" | ctl capability_agents.list) || die "capability_agents.list failed"
  agent_id=$(printf '%s' "$agents" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("status") == "active":
        print(item.get("id", "")); break
')
  [ -n "$agent_id" ] || die "no active capability agent for capability $cap_id"
  state_set CAPABILITY_ID "$cap_id"; state_set AGENT_ID "$agent_id"

  say "== job_bindings.create (job $job_id, release $release_id, executor_kind delivery)"
  binding_out=$(json_doc "job_id=\"$job_id\"" "release_id=\"$release_id\"" executor_kind=delivery \
    "capability_id=\"$cap_id\"" "capability_agent_id=\"$agent_id\"" | ctl job_bindings.create) \
    || die "job_bindings.create refused (the release's executor_kind must be delivery and the five grants present)"
  binding_id=$(printf '%s' "$binding_out" | jfield id)
  [ -n "$binding_id" ] || die "job_bindings.create answered without an id"
  state_set BINDING_ID "$binding_id"

  say "== find and decide the job_binding activation gate"
  local pending binding_approval
  pending=$(printf '{"status":"pending","limit":100}' | ctl approvals.list) || die "approvals.list failed"
  binding_approval=$(printf '%s' "$pending" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("gate") == "job_binding" and sys.argv[1] in (item.get("description") or ""):
        print(item.get("id", "")); break
' "$binding_id")
  [ -n "$binding_approval" ] || die "no pending job_binding gate names binding $binding_id"
  decide "$binding_approval" approve "delivery drill C1: activate the delivery job binding" >/dev/null \
    || die "approvals.decide failed for $binding_approval"
  local binding
  binding=$(printf '{"id":"%s"}' "$binding_id" | ctl job_bindings.get) || die "job_bindings.get failed"
  binding_version=$(printf '%s' "$binding" | jfield version)
  local status kind
  status=$(printf '%s' "$binding" | jfield status)
  kind=$(printf '%s' "$binding" | jfield executor_kind)
  [ "$status" = "active" ] && [ "$kind" = "delivery" ] \
    || die "binding $binding_id is status=$status executor_kind=$kind, not active delivery"
  state_set BINDING_VERSION "$binding_version"
  say "== binding $binding_id active (executor_kind delivery, release $release_hash)"
  say "== setup complete — push the scratch branches next: $0 lanes"
}

# --------------------------------------------------------------------------- lanes

cmd_lanes() {
  [ -n "$DRILL_REPO" ] || die "DRILL_REPO is unset (owner/name of the GitHub repository)"
  local clone=${DRILL_CLONE:-/tmp/delivery-drill-repo}
  say "== operator git for the scratch repository $DRILL_REPO (clone at $clone; nothing is executed here)"
  say "git clone https://github.com/$DRILL_REPO $clone  # or: cd $clone && git fetch origin"
  say "cd $clone && git checkout main && git pull --ff-only"
  say "# base branches (workspace seed and PR base: the executor uses project/<KEY>):"
  say "git branch -f project/$DRILL_KEY_PASS main && git push origin project/$DRILL_KEY_PASS"
  say "git branch -f project/$DRILL_KEY_FAIL main && git push origin project/$DRILL_KEY_FAIL"
  say "# WP-pass lane: one green commit ahead of project/$DRILL_KEY_PASS (keeps the required check green):"
  say "git checkout -B $DRILL_LANE_PASS project/$DRILL_KEY_PASS"
  say "printf 'delivery drill C1 pass\\n' > DELIVERY_DRILL_PASS.txt && git add DELIVERY_DRILL_PASS.txt && git commit -m 'delivery drill C1: WP-pass'"
  say "git push -f origin $DRILL_LANE_PASS"
  say "# WP-fail lane: one commit ahead of project/$DRILL_KEY_FAIL that adds a failing test (the required check goes red at this head):"
  say "git checkout -B $DRILL_LANE_FAIL project/$DRILL_KEY_FAIL"
  say "printf 'delivery drill C1 fail\\n' > DELIVERY_DRILL_FAIL.txt && printf '#!/usr/bin/env bash\\nexit 1\\n' > delivery_drill_fail_test.sh && git add . && git commit -m 'delivery drill C1: WP-fail (failing test)'"
  say "git push -f origin $DRILL_LANE_FAIL"
  say "# the required check '$DRILL_CHECK' must run on pull requests to both base branches"
}

# --------------------------------------------------------------------------- runs

cmd_start() { # pass|fail
  require_transport
  local which="$1" card binding scenario out run_id
  if [ "$which" = "pass" ]; then
    card=$(need CARD_PASS) || exit 1
    scenario=$(need SCENARIO_PASS) || exit 1
  else
    card=$(need CARD_FAIL) || exit 1
    scenario=$(need SCENARIO_FAIL) || exit 1
  fi
  binding=$(need BINDING_ID) || exit 1
  say "== runs.create (card $card, binding $binding, scenario_keys [$scenario])"
  out=$(json_doc "card_id=\"$card\"" "job_binding_id=\"$binding\"" "scenario_keys=[\"$scenario\"]" | ctl runs.create) \
    || die "runs.create refused for card $card"
  run_id=$(printf '%s' "$out" | jfield id)
  [ -n "$run_id" ] || die "runs.create answered without an id"
  if [ "$which" = "pass" ]; then state_set RUN_PASS "$run_id"; else state_set RUN_FAIL "$run_id"; fi
  say "== run $run_id created ($(printf '%s' "$out" | jfield status)); the worker drives run.execute"
}

cmd_wait() { # [pass|fail]
  require_transport
  local which="${1:-pass}" run_id out status deadline
  if [ "$which" = "fail" ]; then run_id=$(need RUN_FAIL) || exit 1; else run_id=$(need RUN_PASS) || exit 1; fi
  deadline=$(( $(date +%s) + DRILL_WAIT_SECONDS ))
  while :; do
    out=$(printf '{"id":"%s"}' "$run_id" | ctl runs.get) || die "runs.get failed for run $run_id"
    status=$(printf '%s' "$out" | jfield run.status)
    case "$status" in
      waiting_approval|succeeded|failed|cancelled|abandoned)
        say "== run $run_id is $status (error_class: $(printf '%s' "$out" | jfield run.error_class))"
        printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
steps = [s for s in d.get("steps") or [] if s.get("attempt") == 1]
steps.sort(key=lambda s: s.get("position", 0))
print("   steps: %d" % len(steps))
for s in steps:
    print("   %2d %-38s %s" % (s.get("position", 0), s.get("action", ""), s.get("status", "")))
'
        return 0;;
    esac
    if [ -n "$DRILL_STUB_DIR" ]; then
      # The stub answers one fixture per call; a status that is not parked/terminal means the
      # fixture sequence is short — stop instead of spinning.
      say "TIMEOUT: stub runs.get answered $status for $run_id (fixture sequence exhausted)"
      return 1
    fi
    [ "$(date +%s)" -lt "$deadline" ] || { say "TIMEOUT: run $run_id is still $status after ${DRILL_WAIT_SECONDS}s"; return 1; }
    sleep "$DRILL_POLL_SECONDS"
  done
}

cmd_approve() { # [pass|fail]
  require_transport
  local which="${1:-pass}" run_id out gate approval_id
  if [ "$which" = "fail" ]; then run_id=$(need RUN_FAIL) || exit 1; else run_id=$(need RUN_PASS) || exit 1; fi
  if [ -z "$APPROVER_TOKEN" ] && [ -z "$DRILL_STUB_DIR" ]; then
    die "APPROVER_TOKEN is unset (a human user token for the approver; the admin CLI records actor_kind=service and is refused human_only_gate)"
  fi
  out=$(printf '{"run_id":"%s","status":"pending","limit":50}' "$run_id" | ctl approvals.list) \
    || die "approvals.list failed for run $run_id"
  gate=$(printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for a in d.get("items", []):
    if a.get("kind") == "development" and a.get("status") == "pending" and a.get("gate") in ("development_projects.review", "development_projects.merge_gate"):
        print(a.get("gate", "")); break
')
  approval_id=$(printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for a in d.get("items", []):
    if a.get("kind") == "development" and a.get("status") == "pending" and a.get("gate") in ("development_projects.review", "development_projects.merge_gate"):
        print(a.get("id", "")); break
')
  [ -n "$approval_id" ] || die "no pending development gate on run $run_id — run wait first"
  say "== approvals.decide $approval_id ($gate, human)"
  decide "$approval_id" approve "delivery drill C1: $gate approved" >/dev/null \
    || die "approvals.decide failed for $approval_id"
  say "== $gate approved"
}

# --------------------------------------------------------------------------- judges

judge_pass() { # run_json dev_json key lane repo dev_id card scenario spec_version
  python3 -I - "$@" <<'PY'
import json, sys

run_p, dev_p, key, lane, repo, dev_id, card, scenario, spec_version = sys.argv[1:10]
rows = []
def emit(status, name, detail=""):
    rows.append(status)
    print("%-10s %s%s" % (status, name, (": " + detail) if detail else ""))

def load(path):
    try:
        with open(path, encoding="utf-8") as fh:
            return json.load(fh)
    except Exception as error:
        return error

ACTIONS = [
    "coding_workspaces.create", "coding_jobs.create", "coding_jobs.get",
    "coding_jobs.create", "coding_jobs.get", "github.pulls_create",
    "development_projects.record_step", "development_projects.record_step",
    "development_projects.record_step", "development_projects.review",
    "development_projects.merge_gate", "github.pulls_merge",
    "development_projects.record_step", "delivery.receipt",
]

run = load(run_p)
if not isinstance(run, dict):
    emit("FAIL", "runs.get", "unreadable: %s" % str(run)[:160])
    print("JUDGE pass: FAIL")
    sys.exit(1)

r = run.get("run") or {}
status = r.get("status")
error_class = r.get("error_class")
if status == "succeeded" and not error_class:
    emit("PASS", "run status", "succeeded")
else:
    emit("FAIL", "run status", "status=%r error_class=%r" % (status, error_class))

steps = [s for s in (run.get("steps") or []) if s.get("attempt") == 1]
steps.sort(key=lambda s: s.get("position", 0))
positions = [s.get("position") for s in steps]
actions = [s.get("action") for s in steps]
if positions == list(range(1, 15)):
    emit("PASS", "14 run_step positions", "1..14 at attempt 1")
else:
    emit("FAIL", "14 run_step positions", "positions=%r" % (positions,))
if actions == ACTIONS:
    emit("PASS", "step actions", "the chain's 14 actions in order")
else:
    emit("FAIL", "step actions", "actions=%r" % (actions,))

bad = [(s.get("position"), s.get("status")) for s in steps if s.get("status") != "succeeded"]
if not bad and len(steps) == 14:
    emit("PASS", "step statuses", "all succeeded")
else:
    emit("FAIL", "step statuses", "not succeeded: %r" % (bad,))

def step(pos):
    for s in steps:
        if s.get("position") == pos:
            return s
    return {}

s5 = step(5)
if s5.get("scenario_keys") == [scenario]:
    emit("PASS", "step 5 scenario plan", scenario)
else:
    emit("FAIL", "step 5 scenario plan", "scenario_keys=%r want [%r]" % (s5.get("scenario_keys"), scenario))
others = [s.get("position") for s in steps if s.get("position") != 5 and s.get("scenario_keys")]
if not others:
    emit("PASS", "only step 5 carries the plan", "every other step's scenario_keys is empty")
else:
    emit("FAIL", "only step 5 carries the plan", "steps with scenario_keys: %r" % (others,))

o6 = step(6).get("output") or {}
number = o6.get("number")
head_sha = ((o6.get("head") or {}).get("sha") or "")
url = o6.get("html_url") or o6.get("url") or ""
if isinstance(number, int) and head_sha and url:
    emit("PASS", "step 6 pull request", "#%s head %s" % (number, head_sha[:12]))
else:
    emit("FAIL", "step 6 pull request", "output=%r" % (o6,))

o9 = step(9).get("output") or {}
if o9.get("verdict") == "green" and o9.get("sha") == head_sha and o9.get("run_id"):
    emit("PASS", "step 9 CI verdict", "green at %s, run_id %s" % (head_sha[:12], o9.get("run_id")))
else:
    emit("FAIL", "step 9 CI verdict", "output=%r" % (o9,))

o10 = step(10).get("output") or {}
o11 = step(11).get("output") or {}
review_id, merge_id = o10.get("approval_id"), o11.get("approval_id")
if review_id and merge_id and review_id != merge_id:
    emit("PASS", "two distinct approval ids", "review %s, merge %s" % (review_id, merge_id))
else:
    emit("FAIL", "two distinct approval ids", "review=%r merge=%r" % (review_id, merge_id))

o12 = step(12).get("output") or {}
merge_sha = o12.get("sha") or ""
if merge_sha and o12.get("merged") is not False:
    emit("PASS", "step 12 squash merge", "merge sha %s" % merge_sha[:12])
else:
    emit("FAIL", "step 12 squash merge", "output=%r" % (o12,))

o14 = step(14).get("output") or {}
o1 = step(1).get("output") or {}
o2 = step(2).get("output") or {}
o4 = step(4).get("output") or {}
checks = [
    ("kind", o14.get("kind"), "delivery_receipt/v1"),
    ("run_id", o14.get("run_id"), r.get("id")),
    ("card_id", o14.get("card_id"), card),
    ("project_key", o14.get("project_key"), key),
    ("development_project_id", o14.get("development_project_id"), dev_id),
    ("repo", o14.get("repo"), repo),
    ("base", o14.get("base"), "project/" + key),
    ("lane", o14.get("lane"), lane),
    ("workspace_id", o14.get("workspace_id"), o1.get("id")),
    ("implement_job_id", o14.get("implement_job_id"), o2.get("id")),
    ("test_job_id", o14.get("test_job_id"), o4.get("id")),
    ("pull_request.number", (o14.get("pull_request") or {}).get("number"), number),
    ("pull_request.head_sha", (o14.get("pull_request") or {}).get("head_sha"), head_sha),
    ("review_approval_id", o14.get("review_approval_id"), review_id),
    ("merge_approval_id", o14.get("merge_approval_id"), merge_id),
    ("merge_sha", o14.get("merge_sha"), merge_sha),
    ("work_package_spec_version", o14.get("work_package_spec_version"), int(spec_version)),
    ("scenario_keys", o14.get("scenario_keys"), [scenario]),
]
broken = [(n, a, b) for (n, a, b) in checks if a != b]
if not broken:
    emit("PASS", "delivery.receipt", "kind delivery_receipt/v1, 18 fields match the chain")
else:
    emit("FAIL", "delivery.receipt", "; ".join("%s=%r want %r" % (n, a, b) for (n, a, b) in broken[:6]))

approvals = run.get("approvals") or []
by_gate = {a.get("gate"): a for a in approvals if a.get("kind") == "development"}
g10, g11 = by_gate.get("development_projects.review"), by_gate.get("development_projects.merge_gate")
if g10 and g11 and g10.get("status") == "approved" and g11.get("status") == "approved" and g10.get("id") == review_id and g11.get("id") == merge_id:
    emit("PASS", "run gates", "review and merge gates approved, ids match steps 10/11")
else:
    emit("FAIL", "run gates", "review=%r merge=%r" % (g10, g11))

dev = load(dev_p)
if not isinstance(dev, dict):
    emit("FAIL", "development_projects.get", "unreadable: %s" % str(dev)[:160])
else:
    dsteps = [s.get("step") for s in (dev.get("steps") or [])]
    if dsteps == ["branch", "pull_request", "ci", "merge"]:
        emit("PASS", "development steps", "branch, pull_request, ci, merge")
    else:
        emit("FAIL", "development steps", "steps=%r" % (dsteps,))
    ev = {s.get("step"): (s.get("evidence") or {}) for s in (dev.get("steps") or [])}
    ci = ev.get("ci") or {}
    merge = ev.get("merge") or {}
    pull = ev.get("pull_request") or {}
    if ci.get("verdict") == "green" and ci.get("sha") == head_sha and (ci.get("github_fact") or {}).get("kind") == "check_runs":
        emit("PASS", "ci evidence", "green at the head, verified against synced check runs")
    else:
        emit("FAIL", "ci evidence", "evidence=%r" % (ci,))
    if merge.get("merge_sha") == merge_sha and (merge.get("github_fact") or {}).get("kind") == "merge":
        emit("PASS", "merge evidence", "merge_sha %s, verified against the synced merge" % merge_sha[:12])
    else:
        emit("FAIL", "merge evidence", "evidence=%r" % (merge,))
    if pull.get("number") == number and (pull.get("github_fact") or {}).get("kind") == "pull_request":
        emit("PASS", "pull_request evidence", "#%s verified against the synced pull request" % number)
    else:
        emit("FAIL", "pull_request evidence", "evidence=%r" % (pull,))
    if dev.get("closure") is None:
        emit("PASS", "development project not closed", "the chain never runs development_projects.close")
    else:
        emit("FAIL", "development project not closed", "closure=%r" % (dev.get("closure"),))

print("JUDGE pass: %s" % ("PASS" if all(row == "PASS" for row in rows) else "FAIL"))
sys.exit(0 if all(row == "PASS" for row in rows) else 1)
PY
}

judge_fail() { # run_json dev_json approvals_json key lane repo dev_id card scenario
  python3 -I - "$@" <<'PY'
import json, sys

run_p, dev_p, appr_p, key, lane, repo, dev_id, card, scenario = sys.argv[1:10]
rows = []
def emit(status, name, detail=""):
    rows.append(status)
    print("%-10s %s%s" % (status, name, (": " + detail) if detail else ""))

def load(path):
    try:
        with open(path, encoding="utf-8") as fh:
            return json.load(fh)
    except Exception as error:
        return error

ACTIONS = [
    "coding_workspaces.create", "coding_jobs.create", "coding_jobs.get",
    "coding_jobs.create", "coding_jobs.get", "github.pulls_create",
    "development_projects.record_step", "development_projects.record_step",
    "development_projects.record_step",
]

run = load(run_p)
if not isinstance(run, dict):
    emit("FAIL", "runs.get", "unreadable: %s" % str(run)[:160])
    print("JUDGE fail: FAIL")
    sys.exit(1)
r = run.get("run") or {}
status, error_class = r.get("status"), r.get("error_class")
if status == "failed" and error_class == "delivery_ci_red":
    emit("PASS", "run status", "failed, error_class delivery_ci_red")
elif status == "failed" and error_class == "delivery_test_failed":
    emit("FAIL", "run status", "error_class delivery_test_failed: the failing test was on the base branch, not the lane (a lane red reaches delivery_ci_red at step 9)")
else:
    emit("FAIL", "run status", "status=%r error_class=%r (want failed / delivery_ci_red)" % (status, error_class))

steps = [s for s in (run.get("steps") or []) if s.get("attempt") == 1]
steps.sort(key=lambda s: s.get("position", 0))
positions = [s.get("position") for s in steps]
actions = [s.get("action") for s in steps]
if positions == list(range(1, 10)):
    emit("PASS", "9 run_step positions", "1..9 at attempt 1 (CI is the last step)")
else:
    emit("FAIL", "9 run_step positions", "positions=%r" % (positions,))
if actions == ACTIONS:
    emit("PASS", "step actions", "steps 1..8 succeeded, step 9 is the CI record")
else:
    emit("FAIL", "step actions", "actions=%r" % (actions,))

bad = [(s.get("position"), s.get("status")) for s in steps if s.get("position", 0) <= 8 and s.get("status") != "succeeded"]
s9 = next((s for s in steps if s.get("position") == 9), {})
if not bad and s9.get("status") == "failed":
    emit("PASS", "step statuses", "1..8 succeeded, 9 failed")
else:
    emit("FAIL", "step statuses", "early failures=%r step9=%r" % (bad, s9.get("status")))

o9 = s9.get("output") or {}
if o9.get("error_class") == "delivery_ci_red" and o9.get("detail"):
    emit("PASS", "step 9 CI refusal", "error_class delivery_ci_red, %s" % str(o9.get("detail"))[:80])
else:
    emit("FAIL", "step 9 CI refusal", "output=%r" % (o9,))

if "github.pulls_merge" not in actions and "delivery.receipt" not in actions and not any(s.get("position", 0) >= 10 for s in steps):
    emit("PASS", "no merge path", "no step 10, no github.pulls_merge, no delivery.receipt")
else:
    emit("FAIL", "no merge path", "actions=%r" % (actions,))

def step(pos):
    return next((s for s in steps if s.get("position") == pos), {})
s5 = step(5)
if s5.get("scenario_keys") == [scenario]:
    emit("PASS", "step 5 scenario plan", scenario)
else:
    emit("FAIL", "step 5 scenario plan", "scenario_keys=%r want [%r]" % (s5.get("scenario_keys"), scenario))

o6 = step(6).get("output") or {}
number = o6.get("number")
head_sha = ((o6.get("head") or {}).get("sha") or "")
if isinstance(number, int) and head_sha:
    emit("PASS", "step 6 pull request", "#%s head %s" % (number, head_sha[:12]))
else:
    emit("FAIL", "step 6 pull request", "output=%r" % (o6,))

merge_shas = []
for s in steps:
    out = s.get("output") or {}
    if isinstance(out, dict):
        if out.get("merge_sha"):
            merge_shas.append((s.get("position"), out.get("merge_sha")))
        if isinstance(out.get("pull_request"), dict) and out["pull_request"].get("merge_sha"):
            merge_shas.append((s.get("position"), out["pull_request"]["merge_sha"]))
if not merge_shas:
    emit("PASS", "no merge sha", "no step output carries a merge sha")
else:
    emit("FAIL", "no merge sha", "merge sha found at %r" % (merge_shas,))

dev = load(dev_p)
if not isinstance(dev, dict):
    emit("FAIL", "development_projects.get", "unreadable: %s" % str(dev)[:160])
else:
    dsteps = [s.get("step") for s in (dev.get("steps") or [])]
    if dsteps == ["branch", "pull_request"]:
        emit("PASS", "development steps", "branch, pull_request only (no ci, no merge)")
    else:
        emit("FAIL", "development steps", "steps=%r want ['branch','pull_request']" % (dsteps,))
    ev = {s.get("step"): (s.get("evidence") or {}) for s in (dev.get("steps") or [])}
    pull = ev.get("pull_request") or {}
    fact = pull.get("github_fact") or {}
    if pull.get("number") == number and fact.get("merged") is False:
        emit("PASS", "pull request open, not merged", "#%s merged=false in the synced fact" % number)
    elif pull.get("number") == number and fact.get("merged") is None:
        emit("FAIL", "pull request open, not merged", "pull_request evidence carries no github_fact.merged")
    else:
        emit("FAIL", "pull request open, not merged", "pull_request evidence=%r" % (pull,))
    if dev.get("closure") is None:
        emit("PASS", "development project not closed", "no closure record")
    else:
        emit("FAIL", "development project not closed", "closure=%r" % (dev.get("closure"),))

appr = load(appr_p)
if not isinstance(appr, dict):
    emit("FAIL", "approvals.list", "unreadable: %s" % str(appr)[:160])
else:
    items = appr.get("items") or []
    gates = [a for a in items if a.get("kind") == "development"]
    if not gates:
        emit("PASS", "no review or merge gate opened", "approvals.list is empty of development gates")
    else:
        emit("FAIL", "no review or merge gate opened", "gates=%r" % ([g.get("gate") for g in gates],))

print("JUDGE fail: %s" % ("PASS" if all(row == "PASS" for row in rows) else "FAIL"))
sys.exit(0 if all(row == "PASS" for row in rows) else 1)
PY
}

# --------------------------------------------------------------------------- assert

cmd_assert() {
  require_transport
  local run_pass run_fail dev_pass dev_fail key_pass key_fail lane_pass lane_fail repo dev_id_pass dev_id_fail card_pass card_fail scen_pass scen_fail spec_pass spec_fail
  run_pass=$(need RUN_PASS) || exit 1
  run_fail=$(need RUN_FAIL) || exit 1
  dev_pass=$(need DEV_PASS) || exit 1
  dev_fail=$(need DEV_FAIL) || exit 1
  key_pass=$(need KEY_PASS) || exit 1
  key_fail=$(need KEY_FAIL) || exit 1
  lane_pass=$(need LANE_PASS) || exit 1
  lane_fail=$(need LANE_FAIL) || exit 1
  repo=$(need REPO) || exit 1
  dev_id_pass="$dev_pass"; dev_id_fail="$dev_fail"
  card_pass=$(need CARD_PASS) || exit 1
  card_fail=$(need CARD_FAIL) || exit 1
  scen_pass=$(need SCENARIO_PASS) || exit 1
  scen_fail=$(need SCENARIO_FAIL) || exit 1
  spec_pass=$(need SPEC_PASS) || exit 1
  spec_fail=$(need SPEC_FAIL) || exit 1

  local tmp; tmp=$(mktemp -d)
  local fails=0

  printf '{"id":"%s"}' "$run_pass" | ctl runs.get > "$tmp/pass-run.json" || die "runs.get failed for $run_pass"
  printf '{"development_project_id":"%s"}' "$dev_pass" | ctl development_projects.get > "$tmp/pass-dev.json" \
    || die "development_projects.get failed for $dev_pass"
  printf '{"id":"%s"}' "$run_fail" | ctl runs.get > "$tmp/fail-run.json" || die "runs.get failed for $run_fail"
  printf '{"development_project_id":"%s"}' "$dev_fail" | ctl development_projects.get > "$tmp/fail-dev.json" \
    || die "development_projects.get failed for $dev_fail"
  printf '{"run_id":"%s","limit":50}' "$run_fail" | ctl approvals.list > "$tmp/fail-approvals.json" \
    || die "approvals.list failed for $run_fail"

  say "== WP-pass ($key_pass)"
  judge_pass "$tmp/pass-run.json" "$tmp/pass-dev.json" "$key_pass" "$lane_pass" "$repo" "$dev_id_pass" "$card_pass" "$scen_pass" "$spec_pass" || fails=$((fails + 1))
  say "== WP-fail ($key_fail)"
  judge_fail "$tmp/fail-run.json" "$tmp/fail-dev.json" "$tmp/fail-approvals.json" "$key_fail" "$lane_fail" "$repo" "$dev_id_fail" "$card_fail" "$scen_fail" || fails=$((fails + 1))
  rm -rf "$tmp"
  if [ "$fails" -ne 0 ]; then say "assert: FAIL ($fails judge(s) failed)"; return 1; fi
  say "assert: PASS"
}

# --------------------------------------------------------------------------- cleanup

cmd_cleanup() {
  require_transport
  local binding_id binding_version binding
  binding_id=$(state_get BINDING_ID)
  if [ -n "$binding_id" ]; then
    binding=$(printf '{"id":"%s"}' "$binding_id" | ctl job_bindings.get 2>/dev/null) || binding=""
    binding_version=$(printf '%s' "$binding" | jfield version)
    if [ -n "$binding_version" ]; then
      say "== job_bindings.retire $binding_id (version $binding_version)"
      printf '%s' "$(json_doc "id=\"$binding_id\"" "version=$binding_version")" | ctl job_bindings.retire >/dev/null \
        || die "job_bindings.retire refused"
      local after; after=$(printf '{"id":"%s"}' "$binding_id" | ctl job_bindings.get) || after=""
      [ "$(printf '%s' "$after" | jfield status)" = "retired" ] || die "binding $binding_id is not retired after retire"
      say "== binding retired"
    fi
  fi

  local repo_id; repo_id=$(state_get REPO_ID)
  if [ -n "$repo_id" ] && [ "$DRILL_KEEP_REPOSITORY" != "1" ] && [ -z "$(state_get DRILL_REPO_EXISTING)" ]; then
    say "== repositories.delete $repo_id (destructive, behind its approved gate)"
    local appr out version
    out=$(printf '%s' "$(json_doc gate=repositories.delete kind=action action=repositories.delete "input={\"id\":\"$repo_id\"}" \
      "description=Delivery drill C1: delete the scratch repository registration")" | ctl approvals.request) \
      || die "approvals.request refused for repositories.delete"
    appr=$(printf '%s' "$out" | jfield id)
    decide "$appr" approve "delivery drill C1: delete the scratch repository registration" >/dev/null \
      || die "approvals.decide failed for $appr"
    local row; row=$(printf '{}' | ctl repositories.list) || row=""
    version=$(printf '%s' "$row" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("id") == sys.argv[1]:
        print(item.get("version", "")); break
' "$repo_id")
    [ -n "$version" ] || die "repository $repo_id not found in repositories.list"
    printf '%s' "$(json_doc "id=\"$repo_id\"" "_version=$version")" | ctl_gated repositories.delete "$appr" >/dev/null \
      || die "repositories.delete refused"
    say "== repository registration deleted"
  elif [ -n "$repo_id" ]; then
    say "== repository $repo_id kept (existing-repository fallback or DRILL_KEEP_REPOSITORY=1)"
  fi

  local secret_id; secret_id=$(state_get SECRET_ID)
  if [ -n "$secret_id" ]; then
    say "== secrets.delete $secret_id (destructive, behind its approved gate)"
    local appr out version
    out=$(printf '%s' "$(json_doc gate=secrets.delete kind=action action=secrets.delete "input={\"id\":\"$secret_id\"}" \
      "description=Delivery drill C1: delete the scratch GitHub credential")" | ctl approvals.request) \
      || die "approvals.request refused for secrets.delete"
    appr=$(printf '%s' "$out" | jfield id)
    decide "$appr" approve "delivery drill C1: delete the scratch GitHub credential" >/dev/null \
      || die "approvals.decide failed for $appr"
    local row; row=$(printf '{}' | ctl secrets.list) || row=""
    version=$(printf '%s' "$row" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
for item in d.get("items", []):
    if item.get("id") == sys.argv[1]:
        print(item.get("version", "")); break
' "$secret_id")
    [ -n "$version" ] || die "secret $secret_id not found in secrets.list"
    printf '%s' "$(json_doc "id=\"$secret_id\"" "_version=$version")" | ctl_gated secrets.delete "$appr" >/dev/null \
      || die "secrets.delete refused"
    say "== secret deleted"
  fi

  local label key project_id view version
  for label in PASS FAIL; do
    project_id=$(state_get "PROJECT_$label")
    key=$(state_get "KEY_$label")
    [ -n "$project_id" ] || continue
    say "== projects.update $project_id ($key): mark meta.test_row = true (public snapshot excludes it)"
    view=$(printf '{"id":"%s"}' "$project_id" | ctl projects.get) || die "projects.get failed for $project_id"
    version=$(printf '%s' "$view" | jfield project.version)
    [ -n "$version" ] || die "projects.get returned no version for $project_id"
    printf '%s' "$(json_doc "id=\"$project_id\"" "_version=$version" 'meta={"test_row":true,"delivery_drill":"C1"}')" \
      | ctl projects.update >/dev/null || die "projects.update refused for $project_id"
    local back
    back=$(printf '{"id":"%s"}' "$project_id" | ctl projects.get) || die "projects.get read-back failed for $project_id"
    printf '%s' "$back" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
meta = (d.get("project") or {}).get("meta") or {}
sys.exit(0 if meta.get("test_row") is True else 1)
' || die "project $project_id read-back does not show meta.test_row true"
    say "== project $key marked test_row (record rows stay: archive refuses a started project, close needs the closure gate)"
  done

  local repos secrets_out
  repos=$(printf '{}' | ctl repositories.list 2>/dev/null) || repos=""
  if [ -n "$repos" ] && [ -z "$(state_get DRILL_REPO_EXISTING)" ] && [ "$DRILL_KEEP_REPOSITORY" != "1" ] && [ -n "$repo_id" ]; then
    printf '%s' "$repos" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
sys.exit(1 if any(i.get("id") == sys.argv[1] for i in d.get("items", [])) else 0)
' "$repo_id" || die "repository $repo_id still listed after delete"
  fi
  secrets_out=$(printf '{}' | ctl secrets.list 2>/dev/null) || secrets_out=""
  if [ -n "$secrets_out" ] && [ -n "$secret_id" ]; then
    printf '%s' "$secrets_out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
sys.exit(1 if any(i.get("id") == sys.argv[1] for i in d.get("items", [])) else 0)
' "$secret_id" || die "secret $secret_id still listed after delete"
  fi

  rm -f "$STATE"
  say "== state file removed: $STATE"
  say "== operator git: close the open WP-fail pull request and delete the scratch branches:"
  say "   gh pr close <number> --repo $DRILL_REPO"
  say "   git push origin --delete project/$DRILL_KEY_PASS project/$DRILL_KEY_FAIL $DRILL_LANE_PASS $DRILL_LANE_FAIL"
}

# --------------------------------------------------------------------------- --self-test

cmd_self_test() {
  local tmp; tmp=$(mktemp -d); local fails=0
  pass() { say "PASS self-test: $*"; }
  fail() { say "FAIL self-test: $*"; fails=$((fails + 1)); }
  local stub="$tmp/stub" state="$tmp/delivery-drill.state" cred="$tmp/credential"
  mkdir -p "$stub"
  printf 'test-credential-not-real' > "$cred"

  # ── fixtures: the full state machine, offline ────────────────────────────────────────────
  python3 -I - "$stub" <<'PY'
import json, os, sys
d = sys.argv[1]
def w(name, obj):
    with open(os.path.join(d, name), "w", encoding="utf-8") as fh:
        json.dump(obj, fh)

GRANTS = [
    {"op": "coding.workspace_create", "max_side_effect": "write"},
    {"op": "coding.jobs_create", "max_side_effect": "write"},
    {"op": "coding.jobs_get", "max_side_effect": "read"},
    {"op": "github.pulls_create", "max_side_effect": "write"},
    {"op": "github.pulls_merge", "max_side_effect": "write"},
]
w("actions_describe.json", {"name": "x", "effect": "write"})
w("secrets_create.json", {"id": "sec-1", "name": "github.delivery-drill", "scope": "tenant", "version": 1})
w("repositories_create.json", {"id": "repo-1", "provider": "github", "url": "https://github.com/acme/drill",
                               "default_branch": "main", "credential_secret_id": "sec-1", "version": 1})
w("approvals_request_dev_gate_set_set.json", {"id": "appr-gateset", "gate": "dev.gate_set_set",
                                              "kind": "development", "status": "pending", "target": "gate_set/repo-1"})
w("approvals_decide_appr-gateset.json", {"id": "appr-gateset", "status": "approved"})
w("dev_gate_set_set_repo-1.json", {"repository_id": "repo-1", "configured": True, "status": "configured",
                                   "required_checks": ["checks"]})
w("dev_gate_set_get_repo-1.json", {"repository_id": "repo-1", "configured": True, "status": "configured",
                                   "required_checks": ["checks"]})
w("development_projects_charter.1.json", {"id": "dev-pass", "project_id": "proj-pass", "repo": "acme/drill",
    "lane": "wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery", "implementer_id": "user-impl",
    "gate_set": ["review", "merge", "deploy"], "status": "chartered", "version": 1})
w("development_projects_charter.2.json", {"id": "dev-fail", "project_id": "proj-fail", "repo": "acme/drill",
    "lane": "wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery", "implementer_id": "user-impl",
    "gate_set": ["review", "merge", "deploy"], "status": "chartered", "version": 1})
w("projects_get_proj-pass.1.json", {"project": {"id": "proj-pass", "key": "DELIVERY-DRILL-PASS", "status": "active",
                                                 "version": 1, "meta": {}}, "boards": [{"id": "board-pass"}]})
w("projects_get_proj-fail.1.json", {"project": {"id": "proj-fail", "key": "DELIVERY-DRILL-FAIL", "status": "active",
                                                 "version": 1, "meta": {}}, "boards": [{"id": "board-fail"}]})
w("boards_get_board-pass.json", {"board": {"id": "board-pass", "project_id": "proj-pass"},
                                 "lists": [{"list": {"id": "list-pass-intake", "kind": "intake"}, "card_count": 0}]})
w("boards_get_board-fail.json", {"board": {"id": "board-fail", "project_id": "proj-fail"},
                                 "lists": [{"list": {"id": "list-fail-intake", "kind": "intake"}, "card_count": 0}]})
w("cards_create.1.json", {"id": "card-pass", "version": 1})
w("cards_create.2.json", {"id": "card-fail", "version": 1})
w("wbs_create_card-pass.json", {"id": "wbs-pass"})
w("wbs_create_card-fail.json", {"id": "wbs-fail"})
w("cards_spec_put_card-pass.json", {"spec": {"card_id": "card-pass", "version": 1}, "scenarios": [], "dod": []})
w("cards_spec_put_card-fail.json", {"spec": {"card_id": "card-fail", "version": 1}, "scenarios": [], "dod": []})
PASS_SCEN = "the-delivery-chain-delivers-a-passing-work-package"
FAIL_SCEN = "a-failing-test-on-the-lane-stops-the-merge"
w("cards_spec_get_card-pass.json", {"spec": {"card_id": "card-pass", "version": 1},
    "scenarios": [{"key": PASS_SCEN, "verify": "C1-PASS"}], "dod": []})
w("cards_spec_get_card-fail.json", {"spec": {"card_id": "card-fail", "version": 1},
    "scenarios": [{"key": FAIL_SCEN, "verify": "C1-FAIL"}], "dod": []})
w("job_catalogue_list.json", {"items": [{"id": "job-be", "key": "backend_engineer", "status": "active",
    "definition": {"executor_kind": "delivery", "grants": GRANTS}}], "next_cursor": None})
w("job_releases_list_job-be.json", [{"id": "rel-1", "job_id": "job-be", "release_hash": "hash-1",
    "status": "published", "version": 1,
    "release_snapshot": {"anatomy": {"executor_kind": "delivery", "grants": GRANTS, "grants_declared": True}}}])
w("capabilities_list.json", {"items": [{"id": "cap-1", "code": "development", "status": "active"}], "next_cursor": None})
w("capability_agents_list_cap-1.json", {"items": [{"id": "agent-1", "key": "backend_engineer",
    "capability_id": "cap-1", "status": "active"}], "next_cursor": None})
w("job_bindings_create_job-be.json", {"id": "bind-1", "job_id": "job-be", "release_id": "rel-1",
    "release_hash": "hash-1", "executor_kind": "delivery", "status": "draft", "version": 1,
    "capability_id": "cap-1", "capability_agent_id": "agent-1"})
w("approvals_list_status_pending.json", {"items": [{"id": "appr-binding", "gate": "job_binding",
    "kind": "job_binding", "status": "pending",
    "description": "Activate job binding bind-1 — delivery on release hash-1"}], "next_cursor": None})
w("approvals_decide_appr-binding.json", {"id": "appr-binding", "status": "approved"})
w("job_bindings_get_bind-1.1.json", {"id": "bind-1", "status": "active", "version": 2,
    "executor_kind": "delivery", "release_hash": "hash-1"})
w("job_bindings_get_bind-1.2.json", {"id": "bind-1", "status": "retired", "version": 3,
    "executor_kind": "delivery", "release_hash": "hash-1"})
w("job_bindings_retire_bind-1.json", {"id": "bind-1", "status": "retired", "version": 3})
w("runs_create_card-pass.json", {"id": "run-pass-1", "status": "queued", "card_id": "card-pass",
                                 "project_id": "proj-pass", "attempt": 1})
w("runs_create_card-fail.json", {"id": "run-fail-1", "status": "queued", "card_id": "card-fail",
                                 "project_id": "proj-fail", "attempt": 1})

ACTIONS = ["coding_workspaces.create", "coding_jobs.create", "coding_jobs.get",
           "coding_jobs.create", "coding_jobs.get", "github.pulls_create",
           "development_projects.record_step", "development_projects.record_step",
           "development_projects.record_step", "development_projects.review",
           "development_projects.merge_gate", "github.pulls_merge",
           "development_projects.record_step", "delivery.receipt"]
HEAD = "0123456789abcdef0123456789abcdef01234567"
MERGE = "89abcdef0123456789abcdef0123456789abcdef"

def step(pos, action, status, output=None, scenario_keys=None):
    return {"id": "s-%d" % pos, "position": pos, "attempt": 1, "action": action, "status": status,
            "input": {}, "output": output or {}, "scenario_keys": scenario_keys or []}

def pass_steps(upto):
    """The first `upto` steps of the pass chain, with the outputs the receipt reads."""
    outs = {
        1: {"id": "ws-1"}, 2: {"id": "job-impl"}, 4: {"id": "job-test"},
        6: {"number": 42, "html_url": "https://github.com/acme/drill/pull/42", "head": {"sha": HEAD}},
        9: {"run_id": "9001", "sha": HEAD, "verdict": "green"},
        10: {"approval_id": "appr-review", "gate": "development_projects.review", "status": "approved"},
        11: {"approval_id": "appr-merge", "gate": "development_projects.merge_gate", "status": "approved"},
        12: {"sha": MERGE, "merged": True},
        14: {"kind": "delivery_receipt/v1", "run_id": "run-pass-1", "card_id": "card-pass",
             "project_key": "DELIVERY-DRILL-PASS", "development_project_id": "dev-pass",
             "repo": "acme/drill", "base": "project/DELIVERY-DRILL-PASS",
             "lane": "wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery", "workspace_id": "ws-1",
             "implement_job_id": "job-impl", "test_job_id": "job-test",
             "pull_request": {"number": 42, "url": "https://github.com/acme/drill/pull/42", "head_sha": HEAD},
             "review_approval_id": "appr-review", "merge_approval_id": "appr-merge",
             "merge_sha": MERGE, "work_package_spec_version": 1, "scenario_keys": [PASS_SCEN]},
    }
    steps = []
    for i in range(upto):
        pos = i + 1
        action = ACTIONS[pos - 1]
        if pos < upto or (pos == upto and upto == 14):
            status = "succeeded"
        elif pos in (10, 11):
            status = "running"
        else:
            status = "running"
        keys = [PASS_SCEN] if pos == 5 else []
        steps.append(step(pos, action, status, outs.get(pos), keys))
    return steps

PASS_APPROVALS = [
    {"id": "appr-review", "gate": "development_projects.review", "kind": "development", "status": "approved"},
    {"id": "appr-merge", "gate": "development_projects.merge_gate", "kind": "development", "status": "approved"},
]
w("runs_get_run-pass-1.1.json", {"run": {"id": "run-pass-1", "status": "waiting_approval", "attempt": 1},
                                 "steps": pass_steps(10), "approvals": [
    {"id": "appr-review", "gate": "development_projects.review", "kind": "development", "status": "pending"}]})
w("runs_get_run-pass-1.2.json", {"run": {"id": "run-pass-1", "status": "waiting_approval", "attempt": 1},
                                 "steps": pass_steps(11), "approvals": PASS_APPROVALS[:1] + [
    {"id": "appr-merge", "gate": "development_projects.merge_gate", "kind": "development", "status": "pending"}]})
w("runs_get_run-pass-1.3.json", {"run": {"id": "run-pass-1", "status": "succeeded", "attempt": 1},
                                 "steps": pass_steps(14), "approvals": PASS_APPROVALS})
w("approvals_list_run_run-pass-1.1.json", {"items": [
    {"id": "appr-review", "run_id": "run-pass-1", "gate": "development_projects.review",
     "kind": "development", "status": "pending"}], "next_cursor": None})
w("approvals_list_run_run-pass-1.2.json", {"items": [
    {"id": "appr-merge", "run_id": "run-pass-1", "gate": "development_projects.merge_gate",
     "kind": "development", "status": "pending"}], "next_cursor": None})
w("approvals_decide_appr-review.json", {"id": "appr-review", "status": "approved"})
w("approvals_decide_appr-merge.json", {"id": "appr-merge", "status": "approved"})
w("development_projects_get_dev-pass.json", {"id": "dev-pass", "project_id": "proj-pass", "steps": [
    {"step": "branch", "evidence": {"name": "wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery", "base": "project/DELIVERY-DRILL-PASS"}},
    {"step": "pull_request", "evidence": {"number": 42, "head_sha": HEAD,
     "github_fact": {"kind": "pull_request", "number": 42, "head_sha": HEAD, "state": "open", "merged": False}}},
    {"step": "ci", "evidence": {"run_id": "9001", "sha": HEAD, "verdict": "green",
     "github_fact": {"kind": "check_runs", "head_sha": HEAD, "verdict": "green"}}},
    {"step": "merge", "evidence": {"merge_sha": MERGE,
     "github_fact": {"kind": "merge", "merge_sha": MERGE, "head_sha": HEAD}}},
], "closure": None})

FAIL_STEPS = [
    step(1, ACTIONS[0], "succeeded", {"id": "ws-2"}),
    step(2, ACTIONS[1], "succeeded", {"id": "job-impl-2"}),
    step(3, ACTIONS[2], "succeeded", {"id": "job-impl-2", "status": "succeeded"}),
    step(4, ACTIONS[3], "succeeded", {"id": "job-test-2"}),
    step(5, ACTIONS[4], "succeeded", {"id": "job-test-2", "status": "succeeded"}, [FAIL_SCEN]),
    step(6, ACTIONS[5], "succeeded", {"number": 43, "html_url": "https://github.com/acme/drill/pull/43", "head": {"sha": HEAD}}),
    step(7, ACTIONS[6], "succeeded", {"step": "branch"}),
    step(8, ACTIONS[7], "succeeded", {"step": "pull_request"}),
    step(9, ACTIONS[8], "failed", {"error_class": "delivery_ci_red",
         "detail": "the GitHub checks at %s failed: checks" % HEAD}, {"error": "delivery_ci_red"}),
]
w("runs_get_run-fail-1.1.json", {"run": {"id": "run-fail-1", "status": "failed", "attempt": 1,
                                         "error_class": "delivery_ci_red",
                                         "error_message": "the GitHub checks at %s failed: checks" % HEAD},
                                 "steps": FAIL_STEPS, "approvals": []})
w("development_projects_get_dev-fail.json", {"id": "dev-fail", "project_id": "proj-fail", "steps": [
    {"step": "branch", "evidence": {"name": "wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery", "base": "project/DELIVERY-DRILL-FAIL"}},
    {"step": "pull_request", "evidence": {"number": 43, "head_sha": HEAD,
     "github_fact": {"kind": "pull_request", "number": 43, "head_sha": HEAD, "state": "open", "merged": False}}},
], "closure": None})
w("approvals_list_run_run-fail-1.json", {"items": [], "next_cursor": None})

# cleanup fixtures
w("approvals_request_repositories_delete.json", {"id": "appr-repo-del", "gate": "repositories.delete",
    "kind": "action", "status": "pending", "target": "repository/repo-1"})
w("approvals_decide_appr-repo-del.json", {"id": "appr-repo-del", "status": "approved"})
w("repositories_delete_repo-1.json", {})
w("approvals_request_secrets_delete.json", {"id": "appr-sec-del", "gate": "secrets.delete",
    "kind": "action", "status": "pending", "target": "secret/sec-1"})
w("approvals_decide_appr-sec-del.json", {"id": "appr-sec-del", "status": "approved"})
w("secrets_delete_sec-1.json", {})
w("repositories_list.1.json", {"items": [{"id": "repo-1", "url": "https://github.com/acme/drill", "version": 1}]})
w("repositories_list.2.json", {"items": []})
w("secrets_list.1.json", {"items": [{"id": "sec-1", "name": "github.delivery-drill", "version": 1}]})
w("secrets_list.2.json", {"items": []})
w("projects_get_proj-pass.2.json", {"project": {"id": "proj-pass", "key": "DELIVERY-DRILL-PASS",
    "status": "active", "version": 1, "meta": {}}, "boards": [{"id": "board-pass"}]})
w("projects_get_proj-pass.3.json", {"project": {"id": "proj-pass", "key": "DELIVERY-DRILL-PASS",
    "status": "active", "version": 2, "meta": {"test_row": True, "delivery_drill": "C1"}}, "boards": [{"id": "board-pass"}]})
w("projects_get_proj-fail.2.json", {"project": {"id": "proj-fail", "key": "DELIVERY-DRILL-FAIL",
    "status": "active", "version": 1, "meta": {}}, "boards": [{"id": "board-fail"}]})
w("projects_get_proj-fail.3.json", {"project": {"id": "proj-fail", "key": "DELIVERY-DRILL-FAIL",
    "status": "active", "version": 2, "meta": {"test_row": True, "delivery_drill": "C1"}}, "boards": [{"id": "board-fail"}]})
w("projects_update_proj-pass.json", {"project": {"id": "proj-pass", "version": 2, "meta": {"test_row": True}}, "boards": []})
w("projects_update_proj-fail.json", {"project": {"id": "proj-fail", "version": 2, "meta": {"test_row": True}}, "boards": []})
PY

  # The env for every stub invocation of the state machine.
  drill() {
    env DRILL_STUB_DIR="$stub" STATE="$state" \
      DRILL_REPO=acme/drill DRILL_CHECK=checks DRILL_IMPLEMENTER_ID=user-impl \
      DRILL_GITHUB_CREDENTIAL_FILE="$cred" \
      DRILL_KEY_PASS=DELIVERY-DRILL-PASS DRILL_KEY_FAIL=DELIVERY-DRILL-FAIL \
      DRILL_LANE_PASS=wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery \
      DRILL_LANE_FAIL=wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery \
      DRILL_BINDING_JOB=backend_engineer DRILL_CARD_TYPE=development_feature_new \
      DRILL_CAPABILITY=development \
      bash "$0" "$@"
  }

  # ── 1. the state machine: prepare -> gates -> pass -> wait -> approve -> ... -> assert -> cleanup
  local step_out rc
  step_out=$(drill prepare 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "pending dev.gate_set_set gate appr-gateset" <<<"$step_out" \
     && grep -q '^SECRET_ID=sec-1$' "$state" && grep -q '^REPO_ID=repo-1$' "$state" \
     && grep -q '^GATESET_APPROVAL_ID=appr-gateset$' "$state"; then
    pass "prepare: secret, repository, gate-set change request saved in the state file"
  else
    fail "prepare (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill gates 2>&1); rc=$?
  if [ "$rc" -eq 0 ] \
     && grep -q '^DEV_PASS=dev-pass$' "$state" && grep -q '^DEV_FAIL=dev-fail$' "$state" \
     && grep -q '^CARD_PASS=card-pass$' "$state" && grep -q '^CARD_FAIL=card-fail$' "$state" \
     && grep -q '^SCENARIO_PASS=the-delivery-chain-delivers-a-passing-work-package$' "$state" \
     && grep -q '^SCENARIO_FAIL=a-failing-test-on-the-lane-stops-the-merge$' "$state" \
     && grep -q '^BINDING_ID=bind-1$' "$state"; then
    pass "gates: gate-set change decided and invoked, both projects chartered, cards+specs, binding active"
  else
    fail "gates (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill lanes 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "project/DELIVERY-DRILL-PASS" <<<"$step_out" \
     && grep -q "wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery" <<<"$step_out"; then
    pass "lanes: prints the operator git commands for both scratch projects"
  else
    fail "lanes (exit $rc)"
  fi

  step_out=$(drill pass-start 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q '^RUN_PASS=run-pass-1$' "$state"; then
    pass "pass-start: runs.create saved RUN_PASS"
  else
    fail "pass-start (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill wait pass 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "run run-pass-1 is waiting_approval" <<<"$step_out" \
     && grep -q "10 development_projects.review" <<<"$step_out"; then
    pass "wait (first park): waiting_approval with the review gate at position 10"
  else
    fail "wait pass #1 (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill approve pass 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "approvals.decide appr-review (development_projects.review, human)" <<<"$step_out"; then
    pass "approve: decides the pending review gate over the human path"
  else
    fail "approve review (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill wait pass 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "11 development_projects.merge_gate" <<<"$step_out"; then
    pass "wait (second park): merge gate at position 11"
  else
    fail "wait pass #2 (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill approve pass 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "approvals.decide appr-merge (development_projects.merge_gate, human)" <<<"$step_out"; then
    pass "approve: decides the pending merge gate"
  else
    fail "approve merge (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill wait pass 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "run run-pass-1 is succeeded" <<<"$step_out" && grep -q "steps: 14" <<<"$step_out"; then
    pass "wait (terminal): succeeded with 14 steps"
  else
    fail "wait pass #3 (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill fail-start 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q '^RUN_FAIL=run-fail-1$' "$state"; then
    pass "fail-start: runs.create saved RUN_FAIL"
  else
    fail "fail-start (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill wait fail 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "run run-fail-1 is failed" <<<"$step_out" \
     && grep -q "delivery_ci_red" <<<"$step_out" && grep -q "steps: 9" <<<"$step_out"; then
    pass "wait (fail): failed with delivery_ci_red and 9 steps"
  else
    fail "wait fail (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill assert 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && grep -q "JUDGE pass: PASS" <<<"$step_out" \
     && grep -q "JUDGE fail: PASS" <<<"$step_out" && grep -q "assert: PASS" <<<"$step_out"; then
    pass "assert: both judges PASS on the stub read-backs"
  else
    fail "assert (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  step_out=$(drill cleanup 2>&1); rc=$?
  if [ "$rc" -eq 0 ] && [ ! -f "$state" ] && grep -q "binding retired" <<<"$step_out" \
     && grep -q "repository registration deleted" <<<"$step_out" \
     && grep -q "secret deleted" <<<"$step_out" \
     && grep -q "marked test_row" <<<"$step_out"; then
    pass "cleanup: binding retired, repository+secret deleted, both projects marked test_row, state removed"
  else
    fail "cleanup (exit $rc): $(tr '\n' '|' <<<"$step_out")"
  fi

  # The stub recorded the chain's calls: the two human decisions went through approvals.decide.
  if grep -q "^approvals.decide" "$stub/calls.log" && grep -q "^dev.gate_set_set" "$stub/calls.log" \
     && grep -q "^runs.create" "$stub/calls.log" && grep -q "^runs.get" "$stub/calls.log"; then
    pass "stub transport: approvals.decide, dev.gate_set_set, runs.create and runs.get all called"
  else
    fail "stub transport: the expected actions are missing from calls.log"
  fi

  # ── 2. the postcondition assertions refuse a broken fixture ──────────────────────────────
  local jtmp="$tmp/judge"; mkdir -p "$jtmp"
  cp "$stub/runs_get_run-pass-1.3.json" "$jtmp/pass-run.json"
  cp "$stub/development_projects_get_dev-pass.json" "$jtmp/pass-dev.json"
  cp "$stub/runs_get_run-fail-1.1.json" "$jtmp/fail-run.json"
  cp "$stub/development_projects_get_dev-fail.json" "$jtmp/fail-dev.json"
  cp "$stub/approvals_list_run_run-fail-1.json" "$jtmp/fail-approvals.json"

  local pass_key="DELIVERY-DRILL-PASS" fail_key="DELIVERY-DRILL-FAIL"
  local pass_lane="wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery" fail_lane="wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery"
  local pass_scen="the-delivery-chain-delivers-a-passing-work-package" fail_scen="a-failing-test-on-the-lane-stops-the-merge"

  judge_pass "$jtmp/pass-run.json" "$jtmp/pass-dev.json" "$pass_key" "$pass_lane" acme/drill dev-pass card-pass "$pass_scen" 1 > "$jtmp/jp-good" 2>&1
  rc=$?
  if [ "$rc" -eq 0 ] && grep -q "JUDGE pass: PASS" "$jtmp/jp-good"; then
    pass "judge_pass: the pass fixture PASSes (14 steps, receipt, gates, development steps)"
  else
    fail "judge_pass PASS fixture (exit $rc): $(tr '\n' '|' < "$jtmp/jp-good")"
  fi

  python3 -I - "$jtmp/pass-run.json" "$jtmp/pass-run-13.json" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1], encoding="utf-8"))
doc["steps"] = [s for s in doc["steps"] if s["position"] != 14]
json.dump(doc, open(sys.argv[2], "w", encoding="utf-8"))
PY
  judge_pass "$jtmp/pass-run-13.json" "$jtmp/pass-dev.json" "$pass_key" "$pass_lane" acme/drill dev-pass card-pass "$pass_scen" 1 > "$jtmp/jp-short" 2>&1
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q "FAIL" "$jtmp/jp-short"; then
    pass "judge_pass: a run missing the receipt step FAILs, exit 1"
  else
    fail "judge_pass short fixture (exit $rc)"
  fi

  judge_fail "$jtmp/fail-run.json" "$jtmp/fail-dev.json" "$jtmp/fail-approvals.json" "$fail_key" "$fail_lane" acme/drill dev-fail card-fail "$fail_scen" > "$jtmp/jf-good" 2>&1
  rc=$?
  if [ "$rc" -eq 0 ] && grep -q "JUDGE fail: PASS" "$jtmp/jf-good"; then
    pass "judge_fail: the fail fixture PASSes (delivery_ci_red at step 9, PR open, no merge path)"
  else
    fail "judge_fail PASS fixture (exit $rc): $(tr '\n' '|' < "$jtmp/jf-good")"
  fi

  python3 -I - "$jtmp/fail-run.json" "$jtmp/fail-run-test.json" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1], encoding="utf-8"))
doc["run"]["error_class"] = "delivery_test_failed"
doc["steps"][8]["output"] = {"error_class": "delivery_test_failed", "detail": "the test job job-test-2 ended failed"}
json.dump(doc, open(sys.argv[2], "w", encoding="utf-8"))
PY
  judge_fail "$jtmp/fail-run-test.json" "$jtmp/fail-dev.json" "$jtmp/fail-approvals.json" "$fail_key" "$fail_lane" acme/drill dev-fail card-fail "$fail_scen" > "$jtmp/jf-test" 2>&1
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q "delivery_test_failed" "$jtmp/jf-test"; then
    pass "judge_fail: delivery_test_failed (a base-branch failure) FAILs the drill assertion, exit 1"
  else
    fail "judge_fail delivery_test_failed fixture (exit $rc)"
  fi

  python3 -I - "$jtmp/fail-run.json" "$jtmp/fail-dev.json" "$jtmp/fail-run-merged.json" "$jtmp/fail-dev-merged.json" <<'PY'
import json, sys
run = json.load(open(sys.argv[1], encoding="utf-8"))
run["steps"].append({"id": "s-10", "position": 10, "attempt": 1,
                     "action": "github.pulls_merge", "status": "succeeded",
                     "input": {}, "output": {"sha": "89abcdef0123456789abcdef0123456789abcdef"}, "scenario_keys": []})
json.dump(run, open(sys.argv[3], "w", encoding="utf-8"))
dev = json.load(open(sys.argv[2], encoding="utf-8"))
dev["steps"].append({"step": "merge", "evidence": {"merge_sha": "89abcdef0123456789abcdef0123456789abcdef"}})
json.dump(dev, open(sys.argv[4], "w", encoding="utf-8"))
PY
  judge_fail "$jtmp/fail-run-merged.json" "$jtmp/fail-dev-merged.json" "$jtmp/fail-approvals.json" "$fail_key" "$fail_lane" acme/drill dev-fail card-fail "$fail_scen" > "$jtmp/jf-merged" 2>&1
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q "no merge path" "$jtmp/jf-merged"; then
    pass "judge_fail: a fail run that reached a merge step FAILs, exit 1"
  else
    fail "judge_fail merged fixture (exit $rc)"
  fi

  python3 -I - "$jtmp/fail-dev.json" "$jtmp/fail-dev-merged-pr.json" <<'PY'
import json, sys
dev = json.load(open(sys.argv[1], encoding="utf-8"))
dev["steps"][1]["evidence"]["github_fact"]["merged"] = True
json.dump(dev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  judge_fail "$jtmp/fail-run.json" "$jtmp/fail-dev-merged-pr.json" "$jtmp/fail-approvals.json" "$fail_key" "$fail_lane" acme/drill dev-fail card-fail "$fail_scen" > "$jtmp/jf-merged-pr" 2>&1
  rc=$?
  if [ "$rc" -eq 1 ] && grep -q "pull request open, not merged" "$jtmp/jf-merged-pr"; then
    pass "judge_fail: a pull request recorded merged=true FAILs, exit 1"
  else
    fail "judge_fail merged-PR fixture (exit $rc)"
  fi

  # ── 3. refusals: a missing required input, a missing state, a missing approver, bad usage ──
  local refuse
  refuse=$(env -u DRILL_STUB_DIR -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST -u CONVEYOR_LOCAL_BIN \
    STATE="$tmp/refuse.state" bash "$0" prepare 2>&1); rc=$?
  if [ "$rc" -eq 1 ] && grep -q "CONVEYOR_SSH_KEY is unset" <<<"$refuse"; then
    pass "refusal: prepare without the operator transport exits 1 naming CONVEYOR_SSH_KEY"
  else
    fail "refusal: prepare without transport (exit $rc): $refuse"
  fi

  refuse=$(env DRILL_STUB_DIR="$stub" STATE="$tmp/refuse.state" bash "$0" prepare 2>&1); rc=$?
  if [ "$rc" -eq 1 ] && grep -q "DRILL_REPO is unset" <<<"$refuse"; then
    pass "refusal: prepare without DRILL_REPO exits 1 naming DRILL_REPO"
  else
    fail "refusal: prepare without DRILL_REPO (exit $rc): $refuse"
  fi

  refuse=$(env DRILL_STUB_DIR="$stub" STATE="$tmp/refuse.state" DRILL_REPO=acme/drill \
    bash "$0" prepare 2>&1); rc=$?
  if [ "$rc" -eq 1 ] && grep -q "DRILL_CHECK is unset" <<<"$refuse"; then
    pass "refusal: prepare without DRILL_CHECK exits 1 naming DRILL_CHECK"
  else
    fail "refusal: prepare without DRILL_CHECK (exit $rc): $refuse"
  fi

  refuse=$(env DRILL_STUB_DIR="$stub" STATE="$tmp/empty.state" bash "$0" wait pass 2>&1); rc=$?
  if [ "$rc" -eq 1 ] && grep -q "state has no RUN_PASS" <<<"$refuse"; then
    pass "refusal: wait with no run in state exits 1 naming RUN_PASS"
  else
    fail "refusal: wait with no state (exit $rc): $refuse"
  fi

  refuse=$(env DRILL_STUB_DIR="$stub" STATE="$tmp/empty.state" bash "$0" assert 2>&1); rc=$?
  if [ "$rc" -eq 1 ] && grep -q "state has no RUN_PASS" <<<"$refuse"; then
    pass "refusal: assert with no runs in state exits 1"
  else
    fail "refusal: assert with no state (exit $rc): $refuse"
  fi

  refuse=$(env -u APPROVER_TOKEN -u DRILL_STUB_DIR CONVEYOR_LOCAL_BIN=/bin/false STATE="$tmp/empty.state" bash "$0" approve pass 2>&1); rc=$?
  if [ "$rc" -eq 1 ] && grep -q "state has no RUN_PASS" <<<"$refuse"; then
    # state refusal precedes the approver check; now seed a run and check the approver refusal
    printf 'RUN_PASS=run-1\n' > "$tmp/approve.state"
    refuse=$(env -u APPROVER_TOKEN -u DRILL_STUB_DIR -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST \
      CONVEYOR_LOCAL_BIN=/bin/true STATE="$tmp/approve.state" bash "$0" approve pass 2>&1); rc=$?
    if [ "$rc" -eq 1 ] && grep -q "APPROVER_TOKEN is unset" <<<"$refuse"; then
      pass "refusal: a human decision without APPROVER_TOKEN exits 1 (the admin CLI cannot satisfy human_only_gate)"
    else
      fail "refusal: approve without APPROVER_TOKEN (exit $rc): $refuse"
    fi
  else
    fail "refusal: approve with no state (exit $rc): $refuse"
  fi

  refuse=$(env DRILL_STUB_DIR="$stub" STATE="$tmp/empty.state" bash "$0" bogus 2>&1); rc=$?
  if [ "$rc" -eq 2 ] && grep -q "usage:" <<<"$refuse"; then
    pass "refusal: an unknown subcommand exits 2 with the usage"
  else
    fail "refusal: unknown subcommand (exit $rc): $refuse"
  fi

  # The script never writes SQL: no psql/sqlx/INSERT in the script body.
  if grep -nE '(^|[^a-z_])(psql|sqlx|INSERT INTO|UPDATE [a-z_]+ SET|DELETE FROM)([^a-z_]|$)' "$0" | grep -v '^[0-9]*: *#' | grep -v 'never writes SQL' | grep -q .; then
    fail "the script must never write SQL (a SQL statement was found)"
  else
    pass "no SQL: the script only invokes actions and the HTTP approvals route"
  fi

  rm -rf "$tmp"
  if [ "$fails" -ne 0 ]; then
    say "self-test: $fails failure(s)"
    return 1
  fi
  say "self-test: PASS — state machine (prepare, gates, pass, fail, assert, cleanup), 5 postcondition fixtures, 6 refusals, no SQL"
}

# --------------------------------------------------------------------------- dispatch

usage() {
  say "usage: $0 {preflight|prepare|gates|lanes|pass-start|wait [pass|fail]|approve [pass|fail]|fail-start|assert|cleanup|--self-test}"
}

case "${1:-}" in
  --self-test) cmd_self_test; exit $?;;
  preflight) cmd_preflight; exit $?;;
  prepare) cmd_prepare; exit $?;;
  gates) cmd_gates; exit $?;;
  lanes) cmd_lanes; exit $?;;
  pass-start) cmd_start pass; exit $?;;
  fail-start) cmd_start fail; exit $?;;
  wait) cmd_wait "${2:-pass}"; exit $?;;
  approve) cmd_approve "${2:-pass}"; exit $?;;
  assert) cmd_assert; exit $?;;
  cleanup) cmd_cleanup; exit $?;;
  ""|-h|--help) usage; exit 2;;
  *) say "FAILED: unknown subcommand '$1'" >&2; usage >&2; exit 2;;
esac
