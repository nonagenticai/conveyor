#!/usr/bin/env bash
# Offline harness for the hierarchical branch/merge model WIRING (ADR 0044, issue #4197).
#
# Proves the pure resolver of `scripts/ci/branch_model.py` (BM.1-BM.8 in branch_model.sh) is
# actually enforced by the live scripts: the `branch-model` job in ci-public.yml, the base-aware
# merge-flow sweep, the base-aware PR contract (work-package path + roll-up path), the claim
# gate's project/tranche order and the sequencing.py exposure.
#
# Pure and offline: a temporary programme record, temporary PR/issue fixtures and the offline
# fake-gh matrix of `test_merge_flow.py` (MQFLOW.7). No network, git writes, clock or live record.
#
# @verify=hbranch.1 the branch-model job checks the hierarchy on PRs that touch it and leaves classify and the shards alone
# @verify=hbranch.2 merge-flow checks conflicts against each PR's own base and enqueues only a main-based PR
# @verify=hbranch.3 the PR contract is base-aware for a work-package PR and delegates a roll-up PR to branch_model
# @verify=hbranch.4 the claim gate refuses a project whose order prerequisites are not complete
# @verify=hbranch.5 sequencing exposes the project and tranche order through branch_model
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "branch_model_wiring.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|hbranch.1|hbranch.2|hbranch.3|hbranch.4|hbranch.5) ;;
  *) echo "branch_model_wiring.sh: unknown scenario $only (want hbranch.1..hbranch.5 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

A="11111111-1111-4111-8111-111111111111"
B="22222222-2222-4222-8222-222222222222"
C="33333333-3333-4333-8333-333333333333"
D="44444444-4444-4444-8444-444444444444"
E="55555555-5555-4555-8555-555555555555"
F="66666666-6666-4666-8666-666666666666"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/branch-model-wiring.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The record fixture: tranche 1 closed, tranche 2 authorised (projects T1, T2), tranche 3 planned
# (project T3), project T0 in tranche 1. T1 has WPs A, B, C; T0 has E; T2 has D; T3 has F.
# `accepted` is a comma-separated list of WP ids with status accepted (the rest stay open).
# `needs-mode`:
#   edges   - the project-level needs edge T1 -> T0 in dependencies.edges (branch_model AND
#             issue_contract both read it)
#   project - the same edge as projects[T1].needs (branch_model.project_needs reads it; the
#             sequencing baseline check does not, so the claim gate's own order check is what
#             refuses the claim)
write_record() { # out accepted-csv needs-mode
  python3 - "$1" "${2:-}" "${3:-edges}" "$A" "$B" "$C" "$D" "$E" "$F" <<'PY'
import json
import sys

out, accepted_csv, needs_mode = sys.argv[1], sys.argv[2], sys.argv[3]
A, B, C, D, E, F = sys.argv[4:10]
accepted = {item for item in accepted_csv.split(",") if item}


def status(wp: str) -> str:
    return "accepted" if wp in accepted else "open"


t1_needs = {"needs": ["T0"]} if needs_mode == "project" else {}
record = {
    "tranches": [
        {"id": "tr1", "number": 1, "name": "Tranche 1", "state": "closed", "depends_on_tranches": [],
         "authorised_at": "2026-11-18T00:00:00+00:00", "authorisation_review_id": "rev1",
         "entry_criteria": "x", "exit_criteria": "y"},
        {"id": "tr2", "number": 2, "name": "Tranche 2", "state": "authorised", "depends_on_tranches": [1],
         "authorised_at": "2026-12-21T00:00:00+00:00", "authorisation_review_id": "rev2",
         "entry_criteria": "x", "exit_criteria": "y"},
        {"id": "tr3", "number": 3, "name": "Tranche 3", "state": "planned", "depends_on_tranches": [2],
         "entry_criteria": "x", "exit_criteria": "y"},
    ],
    "tranche_reviews": [
        {"id": "rev1", "tranche_id": "tr1", "decision": "continue",
         "reviewed_at": "2026-11-18T00:00:00+00:00", "evidence": {}},
        {"id": "rev2", "tranche_id": "tr2", "decision": "continue",
         "reviewed_at": "2026-12-20T00:00:00+00:00", "evidence": {}},
    ],
    "projects": [
        {"id": "p0", "key": "T0", "status": "active", "meta": {"tranche": 1}},
        {"id": "p1", "key": "T1", "status": "active", "meta": {"tranche": 2}, **t1_needs},
        {"id": "p2", "key": "T2", "status": "active", "meta": {"tranche": 2}},
        {"id": "p3", "key": "T3", "status": "active", "meta": {"tranche": 3}},
    ],
    "wbs_nodes": [
        {"id": A, "kind": "work_package", "project_id": "p1", "project_key": "T1",
         "title": "T1 A", "status": status(A), "position": 0},
        {"id": B, "kind": "work_package", "project_id": "p1", "project_key": "T1",
         "title": "T1 B", "status": status(B), "position": 1},
        {"id": C, "kind": "work_package", "project_id": "p1", "project_key": "T1",
         "title": "T1 C", "status": status(C), "position": 2},
        {"id": D, "kind": "work_package", "project_id": "p2", "project_key": "T2",
         "title": "T2 D", "status": status(D), "position": 0},
        {"id": E, "kind": "work_package", "project_id": "p0", "project_key": "T0",
         "title": "T0 E", "status": status(E), "position": 0},
        {"id": F, "kind": "work_package", "project_id": "p3", "project_key": "T3",
         "title": "T3 F", "status": status(F), "position": 0},
    ],
    "project_baselines": [
        {"id": "bl-t1", "project_id": "p1", "kind": "scope", "approved_by": "owner",
         "taken_by": "pm", "taken_at": "2026-12-26T00:00:00+00:00",
         "snapshot": {"frozen": True, "wbs": [{"id": A}, {"id": B}, {"id": C}]}},
        {"id": "bl-t0", "project_id": "p0", "kind": "scope", "approved_by": "owner",
         "taken_by": "pm", "taken_at": "2026-12-26T00:00:00+00:00",
         "snapshot": {"frozen": True, "wbs": [{"id": E}]}},
    ],
    "wbs_dependencies": [],
    "dependencies": {
        "edges": ([{"from": "T1", "to": "T0", "kind": "needs"}]
                  if needs_mode == "edges" else [])
    },
}
json.dump(record, open(out, "w", encoding="utf-8"), indent=1)
PY
}

write_record "$tmp/record-open.json" "" edges
write_record "$tmp/record-t1-done.json" "$A,$B,$C" edges
write_record "$tmp/record-all-done.json" "$A,$B,$C,$D,$E,$F" edges
write_record "$tmp/record-order-open.json" "" project
write_record "$tmp/record-order-done.json" "$E" project

# ---------------------------------------------------------------- hbranch.1 ci-public branch-model job
s_hbranch1() {
  if python3 -I - <<'PY'
import re

wf = open(".github/workflows/ci-public.yml", encoding="utf-8").read()
match = re.search(r"(?ms)^  branch-model:\n(.*?)(?=^  [a-z][a-z0-9-]*:\n)", wf)
assert match, "ci-public.yml has no branch-model job"
block = match.group(1)
for needle in (
    "startsWith(github.event.pull_request.base.ref, 'project/')",
    "startsWith(github.event.pull_request.base.ref, 'tranche/')",
    "startsWith(github.event.pull_request.head.ref, 'wp/')",
    "startsWith(github.event.pull_request.head.ref, 'project/')",
    "startsWith(github.event.pull_request.head.ref, 'tranche/')",
    'live_record.py --repo "$REPO" --out "$work/live-record"',
    'branch_model.py rollup --record "$work/live-record"',
    "actions: read",
    "branch_model.py target --record docs/design/data",
    '--created-at "$opened"',
    "project/*|tranche/*)",
    "install-design-pack-pin.sh",
    "pulls/${PR_NUMBER}",
):
    assert needle in block, f"branch-model job is missing {needle!r}"
assert "needs:" not in block, "branch-model must not gate on classify (classify is unchanged)"

# classify and the shard plan are unchanged: the shard outputs and defaults are still there.
assert "shard_plan: ${{ steps.classify.outputs.shard_plan }}" in wf
assert 'echo "shard_plan=full"' in wf and 'echo "shard_of=8"' in wf
assert "shard_matrix: ${{ steps.classify.outputs.shard_matrix }}" in wf

# The required `checks` aggregate keeps its main-branch needs (the eight contexts).
checks = re.search(r"(?ms)^  checks:\n(.*?)^  [a-z][a-z0-9-]*:\n", wf)
assert checks, "ci-public.yml has no checks job"
needs_line = next(
    (line for line in checks.group(1).splitlines() if line.strip().startswith("needs:")), ""
)
assert needs_line, "checks job has no needs line"
assert "branch-model" in needs_line, "checks must need branch-model: no ruleset requires it (#4626)"

# The harnesses run in checks-early beside sequencing_enforcement.sh.
assert "bash scripts/ci/tests/branch_model.sh" in wf
assert "bash scripts/ci/tests/branch_model_wiring.sh" in wf
PY
  then
    ok "hbranch.1 the branch-model job checks the hierarchy and leaves classify and the shards alone"
  else
    bad "hbranch.1 the ci-public branch-model job wiring is wrong"
  fi
}

# ---------------------------------------------------------------- hbranch.2 merge-flow base-aware
s_hbranch2() {
  local rc=0 out
  out="$(python3 scripts/ci/tests/test_merge_flow.py MQFLOW.7 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *"ok: MQFLOW.7"* ]]; then
    ok "hbranch.2 merge-flow checks conflicts against each PR's own base and enqueues only main"
  else
    bad "hbranch.2 the merge-flow base-aware fixture failed (rc=$rc): $out"
  fi
}

# ---------------------------------------------------------------- hbranch.3 pr_contract paths
s_hbranch3() {
  local rc=0 out
  out="$(python3 -I - "$tmp/record-open.json" "$tmp/record-t1-done.json" "$tmp/record-all-done.json" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import pr_contract

open_record = json.load(open(sys.argv[1], encoding="utf-8"))
t1_done = json.load(open(sys.argv[2], encoding="utf-8"))
all_done = json.load(open(sys.argv[3], encoding="utf-8"))


def codes(gaps):
    return [gap.split("`")[1] if gap.startswith("`") else gap for gap in gaps]


# A work-package PR: wp/ -> main is refused, wp/ -> its project branch is accepted.
refused = pr_contract.branch_target_gaps("", "wp/T1-11111111-demo", "main", open_record)
assert "wrong_base" in codes(refused), refused
assert any("project/T1" in gap for gap in refused), refused
assert pr_contract.branch_target_gaps(
    "", "wp/T1-11111111-demo", "project/T1", open_record, created_at="2026-12-31T09:18:54Z") == []
for late in ("2026-12-31T11:00:00Z", None):
    assert codes(pr_contract.branch_target_gaps(
        "", "wp/T1-11111111-demo", "project/T1", open_record, created_at=late)) == ["package_pr_retired"]
assert "wrong_base" in codes(
    pr_contract.branch_target_gaps("", "wp/T1-11111111-demo", "project/T2", open_record)
)
assert "unknown_project" in codes(
    pr_contract.branch_target_gaps("", "wp/ZZ-11111111-demo", "project/ZZ", open_record)
)

# A project PR: delegated to branch_model.rollup_verdict (package list + Rolls-up marker). None of
# its packages is accepted yet: that follows the merge.
t1 = [node["id"] for node in open_record["wbs_nodes"] if node["project_key"] == "T1"]
listed = "Rolls-up: project T1\n\n## Parts and acceptance criteria\n" + "".join(
    f"\n### `wp:{wp}` x\n\n@verify=S.{wp[:4]}\nScenario: x\n  Given a\n  When b\n  Then c\n" for wp in t1)
assert codes(pr_contract.branch_target_gaps(
    "Rolls-up: project T1\n", "project/T1", "tranche/2-tranche-2", t1_done)) == ["package_list_empty"]
assert pr_contract.branch_target_gaps(listed, "project/T1", "tranche/2-tranche-2", open_record) == []
assert "package_missing" in codes(pr_contract.branch_target_gaps(
    listed.replace(t1[0], t1[1], 1), "project/T1", "tranche/2-tranche-2", open_record))
assert "rollup_marker_missing" in codes(
    pr_contract.branch_target_gaps("Closes #1\n", "project/T1", "tranche/2-tranche-2", t1_done)
)
assert "wrong_base" in codes(
    pr_contract.branch_target_gaps("Rolls-up: project T1\n", "project/T1", "main", t1_done)
)
assert "project_tranche_mismatch" in codes(
    pr_contract.branch_target_gaps(
        "Rolls-up: project T1\n", "project/T1", "tranche/3-tranche-3", t1_done
    )
)

# A tranche roll-up: incomplete projects are refused; complete projects and a closed dependency
# are accepted; a missing marker is refused.
tranche_refused = pr_contract.branch_target_gaps(
    "Rolls-up: tranche 2\n", "tranche/2-tranche-2", "main", t1_done
)
assert "tranche_incomplete" in codes(tranche_refused), tranche_refused
assert pr_contract.branch_target_gaps(
    "Rolls-up: tranche 2\n", "tranche/2-tranche-2", "main", all_done
) == []
assert "rollup_marker_missing" in codes(
    pr_contract.branch_target_gaps("Closes #1\n", "tranche/2-tranche-2", "main", all_done)
)

# The legacy issue lane stays grandfathered (issue/<n>-<slug> -> main), a task branch is refused.
assert pr_contract.branch_target_gaps("", "issue/4197-legacy", "main", open_record) == []
assert "wrong_base" in codes(
    pr_contract.branch_target_gaps("", "issue/4197-legacy", "project/T1", open_record)
)
assert "task_branch_forbidden" in codes(
    pr_contract.branch_target_gaps("", "task/do-a-thing", "main", open_record)
)
PY
)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "hbranch.3 the pr_contract branch/roll-up matrix failed: $out"
    return
  fi
  # CLI: a project PR (no Closes #N) is refused when it leaves out a package ...
  local id
  printf 'Rolls-up: project T1\n\n## Parts and acceptance criteria\n' >"$tmp/rollup-t1.md"
  for id in "$A" "$B" "$C"; do
    if [ "$id" = "$C" ]; then cp "$tmp/rollup-t1.md" "$tmp/rollup-t1-short.md"; fi
    printf '\n### `wp:%s` x\n\n@verify=S.%s\nScenario: x\n  Given a\n  When b\n  Then c\n' "$id" "${id%%-*}" >>"$tmp/rollup-t1.md"
  done
  printf 'Rolls-up: tranche 2\n' >"$tmp/rollup-t2.md"
  printf '' >"$tmp/empty-issue.md"
  rc=0
  out="$(python3 scripts/ci/pr_contract.py --pr-body "$tmp/rollup-t1-short.md" \
    --issue-body "$tmp/empty-issue.md" --head-ref project/T1 --base-ref tranche/2-tranche-2 \
    --record "$tmp/record-open.json" 2>&1)" || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"package_missing"* ]]; then
    bad "hbranch.3 the roll-up CLI did not refuse an unlisted package (rc=$rc): $out"
    return
  fi
  rc=0
  out="$(python3 scripts/ci/pr_contract.py --pr-body "$tmp/rollup-t2.md" \
    --issue-body "$tmp/empty-issue.md" --head-ref tranche/2-tranche-2 --base-ref main \
    --record "$tmp/record-t1-done.json" 2>&1)" || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"tranche_incomplete"* ]]; then
    bad "hbranch.3 the roll-up CLI did not refuse an incomplete tranche (rc=$rc): $out"
    return
  fi
  # ... and passes with the full list, before any package is accepted.
  rc=0
  out="$(python3 scripts/ci/pr_contract.py --pr-body "$tmp/rollup-t1.md" \
    --issue-body "$tmp/empty-issue.md" --head-ref project/T1 --base-ref tranche/2-tranche-2 \
    --record "$tmp/record-open.json" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *"hierarchy target and roll-up contract pass"* ]]; then
    bad "hbranch.3 the roll-up CLI refused a complete project PR (rc=$rc): $out"
    return
  fi
  ok "hbranch.3 the PR contract is base-aware for a work-package PR and delegates roll-ups"
}

# ---------------------------------------------------------------- hbranch.4 claim-check order
write_claim_body() { # out tranche
  cat >"$1" <<BODY
### Goal
A claim-order fixture unit for the hierarchical branch model.

### Plan / audit source
\`docs/plans/03-DELIVERY.md\` § Issue content contract.

### Programme

| Field | Value |
|---|---|
| Tranche | $2 |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |
| Package | #4184 |

### References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | \`docs/plans/03-DELIVERY.md\` § Issue content contract | main@2546fb7273 |

### Baseline
- Code: \`main@2546fb7273\`, measured 2026-12-26

### User story
As a delivery session, I want the claim gate order enforced, so that out-of-order work is refused before a branch exists.

### Parts and acceptance criteria

### P1 — the claim gate
- **HBRANCHG.1** Given a programme record, when the claim contract runs, then it refuses or accepts.
  @verify=HBRANCHG.1
  Scenario: the claim gate decides the unit
    Given a programme record
    When the claim contract check runs
    Then it refuses an out-of-order project and accepts an in-order one
  Verify: \`bash scripts/ci/tests/branch_model_wiring.sh hbranch.4\`

### Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #4184 | hierarchical branch/merge model design | open |

### Definition of ready
- [x] **Independent** — a fixture body only; no shared files
- [x] **Negotiable** — the outcome is fixed; the wording is settled at delivery
- [x] **Valuable** — removes the order gap at claim time
- [x] **Estimable** — baseline main@2546fb7273 and the wiring harness named
- [x] **Small** — one fixture body and one check
- [x] **Testable** — HBRANCHG.1 runs the wiring harness

### Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| HBRANCHG.1 | to fill | \`bash scripts/ci/tests/branch_model_wiring.sh hbranch.4\` |
BODY
}

pinned_issue() { # body labels-json out number
  python3 - "$1" "$2" "$3" "$4" <<'PY'
import json
import sys

body = open(sys.argv[1], encoding="utf-8").read()
labels = json.load(open(sys.argv[2], encoding="utf-8"))
json.dump(
    {
        "number": int(sys.argv[4]),
        "labels": [{"name": name} for name in labels],
        "createdAt": "2026-12-27T00:00:00Z",
        "body": body,
    },
    open(sys.argv[3], "w", encoding="utf-8"),
)
PY
}

s_hbranch4() {
  local rc=0 out
  write_claim_body "$tmp/claim.md" 2
  printf '["unit","T1","wp:%s"]\n' "$A" >"$tmp/labels.json"
  pinned_issue "$tmp/claim.md" "$tmp/labels.json" "$tmp/issue-blocked.json" 9101
  pinned_issue "$tmp/claim.md" "$tmp/labels.json" "$tmp/issue-ready.json" 9102
  local open_units='[{"number":4184,"title":"hierarchical branch/merge model","body":"","labels":[{"name":"unit"}]}]'

  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/issue-blocked.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON="$open_units" \
    python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check 9101 \
    --tranche-table "$tmp/record-order-open.json" \
    --sequencing-table "$tmp/record-order-open.json" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"project_dependency_open"* ]]; then
    bad "hbranch.4 the claim gate did not refuse the out-of-order project (rc=$rc): $out"
    return
  fi
  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/issue-ready.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON="$open_units" \
    python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check 9102 \
    --tranche-table "$tmp/record-order-done.json" \
    --sequencing-table "$tmp/record-order-done.json" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *"claim #9102 allowed"* ]]; then
    bad "hbranch.4 the claim gate refused the in-order project (rc=$rc): $out"
    return
  fi
  # The pure helper: branch_model.order_verdict drives claim_order_gaps.
  if ! python3 -I - "$tmp/record-order-open.json" "$tmp/record-order-done.json" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import board

labels = [{"name": "unit"}, {"name": "T1"}, {"name": "wp:11111111-1111-4111-8111-111111111111"}]
blocked = json.load(open(sys.argv[1], encoding="utf-8"))
ready = json.load(open(sys.argv[2], encoding="utf-8"))
gaps = board.claim_order_gaps(labels, blocked)
assert any("project_dependency_open" in gap for gap in gaps), gaps
assert board.claim_order_gaps(labels, ready) == []
PY
  then
    bad "hbranch.4 claim_order_gaps did not delegate to branch_model.order_verdict"
    return
  fi
  ok "hbranch.4 the claim gate refuses an out-of-order project and admits an in-order one"
}

# ---------------------------------------------------------------- hbranch.5 sequencing exposure
s_hbranch5() {
  if python3 -I - "$tmp/record-open.json" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import branch_model
import sequencing

record = json.load(open(sys.argv[1], encoding="utf-8"))
assert sequencing.project_needs(record) == branch_model.project_needs(record)
assert sequencing.project_needs(record).get("T1") == ["T0"]
assert [
    gap.as_dict() for gap in sequencing.tranche_order_gaps(record, 3)
] == [gap.as_dict() for gap in branch_model.tranche_order_gaps(record, 3)]
codes = {gap["code"] for gap in (g.as_dict() for g in sequencing.tranche_order_gaps(record, 3))}
# #4677: a planned tranche is work-authorised; only a retired tranche is refused as not active.
assert "tranche_dependency_open" in codes, codes
retired = dict(
    record,
    tranches=[dict(t, state="retired") if t["number"] == 3 else t for t in record["tranches"]],
)
retired_codes = {
    gap["code"] for gap in (g.as_dict() for g in sequencing.tranche_order_gaps(retired, 3))
}
assert "tranche_not_active" in retired_codes, retired_codes
verdict = sequencing.order_verdict(record, project_key="T1")
assert verdict == branch_model.order_verdict(record, project_key="T1")
assert verdict["ready"] is False and "project_dependency_open" in verdict["gap_codes"], verdict
PY
  then
    ok "hbranch.5 sequencing exposes project_needs, tranche_order_gaps and order_verdict via branch_model"
  else
    bad "hbranch.5 sequencing does not delegate to branch_model"
  fi
}

if wants hbranch.1; then s_hbranch1; fi
if wants hbranch.2; then s_hbranch2; fi
if wants hbranch.3; then s_hbranch3; fi
if wants hbranch.4; then s_hbranch4; fi
if wants hbranch.5; then s_hbranch5; fi

if [ "$fail" -eq 0 ]; then
  echo "branch_model_wiring: all selected scenarios passed"
  exit 0
fi
exit 1
