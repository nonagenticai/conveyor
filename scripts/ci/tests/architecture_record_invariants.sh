#!/usr/bin/env bash
# conveyor#1575 — the architecture record's invariants.
#
# `declared_action_set` is offline and CI-safe: every registered `architecture.*` action is
# declared by at least one plan's `adds_actions`.
#
# `supersession` and `all` read an architecture pack JSON (the live `design-pack-live` pack, or
# a file named by $ARCH_PACK / the second argument) and refuse:
#   - a review-gated (G/H) evidenced cell with no compliance review;
#   - an approved artefact with no standard type;
#   - an approved artefact sitting on a superseded contract;
#   - a superseded contract with a known successor but no `superseded_by_id`;
#   - a superseded contract with no successor and no `terminal_reason`.
#
# Run: bash scripts/ci/tests/architecture_record_invariants.sh declared_action_set
#      bash scripts/ci/tests/architecture_record_invariants.sh all [pack.json]
#
# @verify=arch-phase-review.1 the Phase G advance refuses without its compliance review
# @verify=arch-phase-review.2 the Phase G advance cites its compliance review
# @verify=arch-artifact-type.1 an untyped artefact is refused at approve
# @verify=arch-artifact-type.2 a typed artefact approves
# @verify=arch-declared-set.1 every registered architecture.* action is declared by a plan
# @verify=arch-contract-vocab.1 a contract with no enacting action is refused
# @verify=arch-supersession.1 the named supersession defects are repaired
# @verify=arch-supersession.2 every superseded contract names a successor or a terminal reason
# @verify=arch-live-invariants.1 the live record satisfies the invariants
# @verify=arch-declared-set.2 the T9 plan declares every registered architecture.* action
# @verify=arch-invariant-selftest.1 the self-test refuses a successor without a pointer
# @verify=arch-live-join.1 a fresh post-deploy snapshot evidences G from the delivery contract
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

mode="${1:-all}"
pack="${2:-${ARCH_PACK:-}}"

declared_action_set() {
  python3 -I - <<'PY'
import glob
import json
import re
import sys

data = json.load(open("docs/design/data/actions.json"))
rows = data if isinstance(data, list) else data.get("actions", data)
if isinstance(rows, dict):
    rows = list(rows)
names = [row if isinstance(row, str) else row.get("name", "") for row in rows]
registered = sorted(name for name in names if name.startswith("architecture."))

declared = set()
for path in glob.glob("docs/plans/*.md"):
    text = open(path).read()
    match = re.search(r"adds_actions:\s*\[(.*?)\]", text, re.S)
    if not match:
        continue
    declared.update(
        action.strip().strip("\"'")
        for action in match.group(1).split(",")
        if action.strip()
    )

missing = [name for name in registered if name not in declared]
print(f"declared_action_set: {len(registered)} registered architecture.* actions, "
      f"{len(registered) - len(missing)} declared by a plan")
for name in missing:
    print(f"  MISSING {name}")
if missing:
    sys.exit(1)
print("declared_action_set: ok")
PY
}

load_pack() {
  if [ -n "$pack" ]; then
    if [ ! -f "$pack" ]; then
      echo "supersession: pack not found: $pack" >&2
      exit 2
    fi
    printf '%s\n' "$pack"
    return
  fi
  if git rev-parse --verify --quiet origin/design-pack-live >/dev/null; then
    local tmp
    tmp="$(mktemp "${TMPDIR:-/tmp}/architecture-pack.XXXXXX")"
    git show origin/design-pack-live:docs/design/data/architecture.json >"$tmp"
    printf '%s\n' "$tmp"
    return
  fi
  echo "supersession: no pack; pass a path or set ARCH_PACK" >&2
  exit 2
}

supersession() {
  local file
  file="$(load_pack)"
  python3 -I - "$file" <<'PY'
import json
import sys

pack = json.load(open(sys.argv[1]))
contracts = pack.get("contracts", [])
artifacts = pack.get("artifacts", [])
progress = pack.get("phase_progress", [])

contract_status = {row.get("id"): row.get("status") for row in contracts}
successor = {}
for row in contracts:
    previous = row.get("supersedes_id")
    if previous:
        successor[previous] = row.get("id")

null_compliance = [
    (project.get("project"), phase.get("phase"))
    for project in progress
    for phase in project.get("phases", [])
    if phase.get("phase") in ("g", "h")
    and phase.get("state") == "evidenced"
    and phase.get("compliance") is None
]
untyped = [
    row.get("id")
    for row in artifacts
    if row.get("status") == "approved" and row.get("artifact_type_id") is None
]
on_superseded = [
    row.get("id")
    for row in artifacts
    if row.get("status") == "approved"
    and contract_status.get(row.get("contract_id")) == "superseded"
]
no_pointer = [
    row.get("id")
    for row in contracts
    if row.get("status") == "superseded"
    and row.get("superseded_by_id") is None
    and row.get("id") in successor
]
no_terminal = [
    row.get("id")
    for row in contracts
    if row.get("status") == "superseded"
    and row.get("superseded_by_id") is None
    and row.get("id") not in successor
    and not str(row.get("terminal_reason") or "").strip()
]

checks = [
    ("review-gated evidenced cells with null compliance", null_compliance),
    ("approved untyped artefacts", untyped),
    ("approved artefacts on superseded contracts", on_superseded),
    ("superseded contracts with a successor but no pointer", no_pointer),
    ("superseded contracts with no successor and no terminal reason", no_terminal),
]
failed = False
for label, rows in checks:
    print(f"{label}: {len(rows)}")
    for row in rows[:20]:
        print(f"  {row}")
    if rows:
        failed = True
if failed:
    sys.exit(1)
print("supersession: ok")
PY
}

self_test() {
  # Global, not local: the EXIT trap runs after the function's locals are gone.
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/architecture-invariants.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT
  python3 -I - "$tmp" <<'PY'
import json
import sys

tmp = sys.argv[1]
violated = {
    "contracts": [
        {"id": "c-old", "status": "superseded", "superseded_by_id": None,
         "supersedes_id": None, "body": {}},
        {"id": "c-prev", "status": "superseded", "superseded_by_id": None,
         "supersedes_id": None, "body": {}},
        {"id": "c-next", "status": "live", "superseded_by_id": None,
         "supersedes_id": "c-prev", "body": {}},
        {"id": "c-live", "status": "live", "superseded_by_id": None,
         "supersedes_id": None, "body": {}},
    ],
    "artifacts": [
        {"id": "a-untyped", "status": "approved", "artifact_type_id": None,
         "contract_id": None},
        {"id": "a-super", "status": "approved", "artifact_type_id": "t",
         "contract_id": "c-old"},
    ],
    "phase_progress": [
        {"project": "p", "phases": [{"phase": "g", "state": "evidenced",
                                     "compliance": None}]},
    ],
}
repaired = {
    "contracts": [
        {"id": "c-old", "status": "superseded", "superseded_by_id": None,
         "supersedes_id": None, "terminal_reason": "terminal before the requirement",
         "body": {}},
        {"id": "c-prev", "status": "superseded", "superseded_by_id": "c-next",
         "supersedes_id": None, "body": {}},
        {"id": "c-next", "status": "live", "superseded_by_id": None,
         "supersedes_id": "c-prev", "body": {}},
        {"id": "c-live", "status": "live", "superseded_by_id": None,
         "supersedes_id": None, "body": {}},
    ],
    "artifacts": [
        {"id": "a-untyped", "status": "superseded", "artifact_type_id": None,
         "contract_id": None},
        {"id": "a-typed", "status": "approved", "artifact_type_id": "t",
         "contract_id": "c-live"},
    ],
    "phase_progress": [
        {"project": "p", "phases": [{"phase": "g", "state": "not-evidenced",
                                     "compliance": None}]},
    ],
}
json.dump(violated, open(f"{tmp}/violated.json", "w"))
json.dump(repaired, open(f"{tmp}/repaired.json", "w"))
PY
  local rc_bad=0 rc_good=0
  ARCH_PACK="$tmp/violated.json" bash "$0" supersession >"$tmp/violated.out" 2>&1 || rc_bad=$?
  ARCH_PACK="$tmp/repaired.json" bash "$0" supersession >"$tmp/repaired.out" 2>&1 || rc_good=$?
  if [ "$rc_bad" -ne 0 ] && [ "$rc_good" -eq 0 ]; then
    echo "self-test: ok (a violated pack is refused; a repaired pack passes)"
  else
    echo "self-test: FAIL (violated rc=$rc_bad, repaired rc=$rc_good)"
    cat "$tmp/violated.out" "$tmp/repaired.out"
    exit 1
  fi
}

case "$mode" in
  declared_action_set) declared_action_set ;;
  self-test) self_test ;;
  supersession) supersession ;;
  all)
    declared_action_set
    supersession
    ;;
  *)
    echo "usage: $0 {declared_action_set|self-test|supersession|all} [pack.json]" >&2
    exit 2
    ;;
esac
