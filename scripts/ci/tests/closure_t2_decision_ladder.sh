#!/usr/bin/env bash
# closure_t2_decision_ladder.sh — the T2 decision-ladder P1 findings are delivered and owned (#3065).
#
#   bash scripts/ci/tests/closure_t2_decision_ladder.sh
#   bash scripts/ci/tests/closure_t2_decision_ladder.sh CLOWN.T2.1
#   bash scripts/ci/tests/closure_t2_decision_ladder.sh CLOWN.T2.2
#
# #3065 carries the two T2 decision-ladder closure-review P1 findings (v1-t2-3 and v1-t2-6).
# For each finding this harness proves two things offline:
#   (a) every closure-review ledger row naming the finding is carried by OPEN unit #3065 —
#       resolved against the issue registry first and the owners supplement second — and never
#       by a closed carrier;
#   (b) the delivered code and test witnesses exist in the tree: the test files and their named
#       #[tokio::test] functions, the `@verify` tags the fixes carry, and the publish-gate /
#       human-decision gate-binding symbols the two fixes rely on.
# CLOWN.T2.1 also runs the T2 decision-ladder gate's `--self-test` mapping check; the compile and
# test verdict stays with preflight/CI.
#
# @verify=CLOWN.T2.1 — v1-t2-3: the ledger item is carried by OPEN #3065 and the refinement
#                 publish-gate witnesses are present (refinements_publish_requires_a_decision
#                 carrying the LIFE.8 tag; a_refinement_cannot_publish_without_its_gate,
#                 a_refinement_gate_for_another_policy_cannot_authorise_this_one,
#                 a_human_approved_refinement_gate_publishes; REFINEMENT_PUBLISH_GATE,
#                 refinements_publish, human_approved_gate_tx, publish_refinement_tx), and the T2
#                 gate self-test exits 0.
# @verify=CLOWN.T2.2 — v1-t2-6: the ledger item is carried by OPEN #3065 and the human-decision
#                 gate-binding witnesses are present (a_decision_cites_the_gate_that_posed_it
#                 carrying the LIFE.9 tag; a_human_decision_cannot_cite_an_approval_for_another_gate,
#                 a_gateless_human_decision_without_a_card_must_cite_its_projects_approval;
#                 expected_gate, gate_missing, policy_gate_for_kind_tx and the human_approved_gate_tx
#                 gate/card/project binding).
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

ledger="docs/evidence/closure-open-items.json"
registry="docs/design/data/issues.json"
owners="docs/evidence/closure-open-owners.json"
gate_self="scripts/check-t2-decision-ladder-gate.py"

want="${1:-all}"
case "$want" in
  all|CLOWN.T2.1|CLOWN.T2.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_t2_decision_ladder.sh [CLOWN.T2.1|CLOWN.T2.2]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

# check_carrier <finding token> — exit 0 when the ledger records the finding and every matching
# row's carrier is OPEN #3065 with the unit and T2 labels in the registry or owners supplement.
check_carrier() {
  local token="$1"
  if [ ! -s "$ledger" ] || [ ! -s "$registry" ] || [ ! -s "$owners" ]; then
    echo "the ledger, issue registry or owners supplement is missing or empty" >&2
    return 1
  fi
  python3 -I - "$ledger" "$registry" "$owners" "$token" <<'PY'
import json
import re
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8"))
owners = json.load(open(sys.argv[3], encoding="utf-8"))
token = sys.argv[4]

rows = {row["number"]: row for row in registry.get("issues", [])}
for row in owners.get("issues", []):
    rows.setdefault(row["number"], row)


def labels_of(row):
    names = set()
    for label in row.get("labels", []) or []:
        if isinstance(label, str):
            names.add(label)
        elif isinstance(label, dict) and label.get("name"):
            names.add(label["name"])
    return names


pattern = re.compile(rf"(?<![A-Za-z0-9._-]){re.escape(token)}(?![A-Za-z0-9._-])")
matches = []
for review in ledger.get("reviews", []):
    for item in review.get("items", []):
        if pattern.search(item.get("text") or ""):
            matches.append((review.get("review"), item.get("carrier")))

problems = []
if not matches:
    problems.append(f"no closure-review item names {token} in the ledger")
for review, carrier in matches:
    if carrier != "issue:3065":
        problems.append(f"{review} :: {token} carrier is {carrier!r}, not issue:3065")
unit = rows.get(3065)
if unit is None:
    problems.append("#3065 is absent from the registry and owners supplement")
else:
    state = str(unit.get("state") or "").strip().upper()
    if state != "OPEN":
        problems.append(f"#3065 is {state}, not OPEN")
    labels = labels_of(unit)
    if "unit" not in labels:
        problems.append("#3065 is not a unit issue")
    if "T2" not in labels:
        problems.append("#3065 is not labelled T2")
if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print(f"{len(matches)} closure-review row(s) for {token} carried by OPEN #3065")
PY
}

# check_witness_t2_3 — the v1-t2-3 refinement publish-gate witnesses, statically.
check_witness_t2_3() {
  python3 -I - <<'PY'
import re
from pathlib import Path

problems = []


def read(path):
    p = Path(path)
    if not p.is_file():
        problems.append(f"{path} is missing")
        return None
    return p.read_text(encoding="utf-8")


def function_body(source, name):
    if source is None:
        return None
    match = re.search(rf"\bfn\s+{re.escape(name)}\s*\(", source)
    if not match:
        return None
    brace = source.find("{", match.end())
    if brace < 0:
        return None
    depth = 0
    for pos in range(brace, len(source)):
        char = source[pos]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[brace : pos + 1]
    return None


def require_fn(path, source, name):
    body = function_body(source, name)
    if body is None:
        problems.append(f"{path} does not define fn {name}")
    return body


refinement_gate = read("crates/actions/tests/refinement_gate.rs")
if refinement_gate is not None:
    body = require_fn(
        "crates/actions/tests/refinement_gate.rs",
        refinement_gate,
        "refinements_publish_requires_a_decision",
    )
    if body is not None and "@verify=LIFE.8" not in refinement_gate:
        problems.append("refinement_gate.rs does not carry @verify=LIFE.8")

decision_ladder = read("crates/actions/tests/decision_ladder.rs")
for name in (
    "a_refinement_cannot_publish_without_its_gate",
    "a_refinement_gate_for_another_policy_cannot_authorise_this_one",
    "a_human_approved_refinement_gate_publishes",
):
    require_fn("crates/actions/tests/decision_ladder.rs", decision_ladder, name)

ladder = read("crates/actions/src/ladder/mod.rs")
if ladder is not None:
    if 'pub const REFINEMENT_PUBLISH_GATE: &str = "refinement.publish";' not in ladder:
        problems.append(
            'ladder/mod.rs does not declare REFINEMENT_PUBLISH_GATE = "refinement.publish"'
        )
    publish_body = require_fn("crates/actions/src/ladder/mod.rs", ladder, "refinements_publish")
    if publish_body is not None:
        for needle in (
            "human_approved_gate_tx",
            "Some(REFINEMENT_PUBLISH_GATE)",
            "Some(target.as_str())",
            "approval_missing",
            "publish_refinement_tx",
        ):
            if needle not in publish_body:
                problems.append(f"refinements_publish does not contain {needle!r}")
    require_fn("crates/actions/src/ladder/mod.rs", ladder, "human_approved_gate_tx")

store = read("crates/store/src/ladder.rs")
if store is not None and "pub async fn publish_refinement_tx(" not in store:
    problems.append("store/ladder.rs does not define publish_refinement_tx")

if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print("v1-t2-3 code and test witnesses are present")
PY
}

# check_witness_t2_6 — the v1-t2-6 human-decision gate-binding witnesses, statically.
check_witness_t2_6() {
  python3 -I - <<'PY'
import re
from pathlib import Path

problems = []


def read(path):
    p = Path(path)
    if not p.is_file():
        problems.append(f"{path} is missing")
        return None
    return p.read_text(encoding="utf-8")


def function_body(source, name):
    if source is None:
        return None
    match = re.search(rf"\bfn\s+{re.escape(name)}\s*\(", source)
    if not match:
        return None
    brace = source.find("{", match.end())
    if brace < 0:
        return None
    depth = 0
    for pos in range(brace, len(source)):
        char = source[pos]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[brace : pos + 1]
    return None


def require_fn(path, source, name):
    body = function_body(source, name)
    if body is None:
        problems.append(f"{path} does not define fn {name}")
    return body


approvals = read("crates/actions/tests/approvals.rs")
if approvals is not None:
    require_fn(
        "crates/actions/tests/approvals.rs",
        approvals,
        "a_decision_cites_the_gate_that_posed_it",
    )
    if "@verify=LIFE.9" not in approvals:
        problems.append("approvals.rs does not carry @verify=LIFE.9")

human_gate = read("crates/actions/tests/ladder_human_gate.rs")
for name in (
    "a_human_decision_cannot_cite_an_approval_for_another_gate",
    "a_gateless_human_decision_without_a_card_must_cite_its_projects_approval",
):
    require_fn("crates/actions/tests/ladder_human_gate.rs", human_gate, name)

ladder = read("crates/actions/src/ladder/mod.rs")
if ladder is not None:
    approved_body = require_fn("crates/actions/src/ladder/mod.rs", ladder, "human_approved_gate_tx")
    if approved_body is not None:
        for needle in (
            "approval.gate != gate",
            "approval.card_id != card_id",
            "approval.project_id != project_id",
            'decided_by_kind == "human"',
        ):
            if needle not in approved_body:
                problems.append(f"human_approved_gate_tx does not contain {needle!r}")
    record_body = require_fn("crates/actions/src/ladder/mod.rs", ladder, "ladder_record")
    if record_body is not None:
        for needle in (
            "expected_gate",
            "policy_gate_for_kind_tx",
            "gate_missing",
            "expected_gate.as_deref()",
            "human_approved_gate_tx",
        ):
            if needle not in record_body:
                problems.append(f"ladder_record does not contain {needle!r}")
    require_fn("crates/actions/src/ladder/mod.rs", ladder, "policy_gate_for_kind_tx")

if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print("v1-t2-6 code and test witnesses are present")
PY
}

run_t2_1() {
  local out rc
  rc=0
  out="$(check_carrier "v1-t2-3" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  rc=0
  out="$(check_witness_t2_3 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  if [ ! -s "$gate_self" ]; then
    echo "the T2 decision-ladder gate script $gate_self is missing" >&2
    return 1
  fi
  rc=0
  out="$(python3 -I "$gate_self" --self-test 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "check-t2-decision-ladder-gate.py --self-test exited $rc" >&2
    printf '%s\n' "$out" >&2
    return 1
  fi
  return 0
}

run_t2_2() {
  local out rc
  rc=0
  out="$(check_carrier "v1-t2-6" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  rc=0
  out="$(check_witness_t2_6 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  return 0
}

if [ "$want" = "all" ] || [ "$want" = "CLOWN.T2.1" ]; then
  if run_t2_1; then
    ok "CLOWN.T2.1 v1-t2-3 is carried by OPEN #3065 and the refinement publish-gate witnesses are present (T2 gate self-test exit 0)"
  else
    bad "CLOWN.T2.1 v1-t2-3 is not carried by OPEN #3065 or a delivered witness is absent"
  fi
fi

if [ "$want" = "all" ] || [ "$want" = "CLOWN.T2.2" ]; then
  if run_t2_2; then
    ok "CLOWN.T2.2 v1-t2-6 is carried by OPEN #3065 and the human-decision gate-binding witnesses are present"
  else
    bad "CLOWN.T2.2 v1-t2-6 is not carried by OPEN #3065 or a delivered witness is absent"
  fi
fi

exit "$fail"
