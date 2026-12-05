#!/usr/bin/env bash
# conveyor#1578 — the T19F use cases and the data family have owners.
#
#   use_case_owners  P1: every use_case names a registered action, or a recorded descope.
#   realization_links P2: the decision-forum process realizes the use cases it serves, per use
#                        case, and the offline model checker still passes (P2.2).
#   data_family_owner P3: the data architecture declares one owner and marks the other form.
#
# Run: bash scripts/ci/tests/use_case_owners.sh [use_case_owners|realization_links|data_family_owner]
#
# @verify=use-case-owner.1 every use case names a registered action or a recorded descope
# @verify=use-case-owner.2 the two measured-unowned use cases resolve
# @verify=use-case-link.1 the decision-forum realization link names the use cases it serves
# @verify=use-case-link.2 the offline model check still passes
# @verify=data-family-owner.1 the data family has one declared owner and a marked losing form
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

MODEL="docs/architecture/t19f/models/b_hld.uml.json"
PROCESS="docs/architecture/t19f/processes/decision_forum.json"
STANDARD="docs/design/architecture/data-architecture.md"
ACTIONS="docs/design/data/actions.json"

check_owners() {
  python3 -I - "$MODEL" "$ACTIONS" <<'PY'
import json
import sys

model = json.load(open(sys.argv[1]))
rows = json.load(open(sys.argv[2]))
if isinstance(rows, list):
    names = [row if isinstance(row, str) else row.get("name", "") for row in rows]
elif isinstance(rows, dict):
    values = rows.get("actions", rows)
    names = list(values) if isinstance(values, dict) else [
        row if isinstance(row, str) else row.get("name", "") for row in values
    ]
else:
    names = []
registered = set(names)
use_cases = [e for e in model.get("elements") or [] if e.get("kind") == "use_case"]
problems = []
if len(use_cases) != 8:
    problems.append(f"the model carries {len(use_cases)} use cases, not 8")
for use_case in use_cases:
    key = use_case.get("key")
    owner = use_case.get("owner")
    descope = use_case.get("descope")
    if owner:
        if owner not in registered:
            problems.append(f"{key}: owner {owner!r} is not a registered action")
    elif descope:
        reason = descope.get("reason") if isinstance(descope, dict) else str(descope)
        if not str(reason or "").strip():
            problems.append(f"{key}: the descope carries no reason")
    else:
        problems.append(f"{key}: names neither an owner action nor a descope")
for key in ("uc-author-policy", "uc-materialise-cadence"):
    use_case = next((u for u in use_cases if u.get("key") == key), None)
    if use_case is None:
        problems.append(f"{key}: the audited use case is missing")
    elif not use_case.get("owner") and not use_case.get("descope"):
        problems.append(f"{key}: the audited unowned use case still has no owner")
for problem in problems:
    print(f"  {problem}")
if problems:
    sys.exit(1)
print(f"  {len(use_cases)} use cases, each owned or descoped")
PY
}

check_links() {
  python3 -I - "$MODEL" "$PROCESS" <<'PY'
import json
import sys

model = json.load(open(sys.argv[1]))
process = json.load(open(sys.argv[2]))
use_cases = {
    element.get("key")
    for element in model.get("elements") or []
    if element.get("kind") == "use_case"
}
problems = []
realizations = [
    link for link in process.get("links") or []
    if link.get("to") == "business_use_case" and link.get("kind") == "realization"
]
if not realizations:
    problems.append("the process carries no realization link to business_use_case")
for link in realizations:
    elements = link.get("elements")
    if elements is None:
        problems.append("a whole-artefact realization link remains")
        continue
    if not isinstance(elements, list) or not elements:
        problems.append("a realization link carries no use-case elements")
        continue
    for element in elements:
        if element not in use_cases:
            problems.append(f"{element!r} is not a use_case in the model")
    if set(elements) == use_cases:
        problems.append("the link claims every use case, including the two outside the process")
for problem in problems:
    print(f"  {problem}")
if problems:
    sys.exit(1)
print(f"  {len(realizations)} realization link(s), each naming the use cases it serves")
PY
  python3 -I scripts/model-artefacts.py --check --project t19f
}

check_data_owner() {
  python3 -I - "$STANDARD" <<'PY'
import sys

text = open(sys.argv[1]).read()
problems = []
if "data family" not in text.lower():
    problems.append("the standard does not name the data family")
if "ArchiMate" not in text or "data_entity_catalog" not in text:
    problems.append("the standard does not declare the ArchiMate data_entity_catalog as the owner")
if "logical_data" not in text:
    problems.append("the standard does not name the UML logical_data form")
if "derived" not in text and "retired" not in text:
    problems.append("the standard does not mark the losing form derived or retired")
if "one owner" not in text:
    problems.append("the standard does not declare one owner")
for problem in problems:
    print(f"  {problem}")
if problems:
    sys.exit(1)
print("  one data-family owner declared; the other form is marked derived or retired")
PY
}

run() {
  local name="$1" fn="$2"
  set +e
  out="$("$fn" 2>&1)"
  rc=$?
  set -e
  printf '%s\n' "$out"
  if [ "$rc" -eq 0 ]; then ok "$name"; else bad "$name"; fi
}

mode="${1:-all}"
case "$mode" in
  use_case_owners) run "P1 every use case has an owner" check_owners ;;
  realization_links) run "P2 the realization link is per use case" check_links ;;
  data_family_owner) run "P3 the data family has one owner" check_data_owner ;;
  all)
    run "P1 every use case has an owner" check_owners
    run "P2 the realization link is per use case" check_links
    run "P3 the data family has one owner" check_data_owner
    ;;
  *)
    echo "usage: $0 {use_case_owners|realization_links|data_family_owner|all}" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "use_case_owners: $pass passed, $fail failed"
  exit 1
fi
echo "use_case_owners: $pass passed, 0 failed"
