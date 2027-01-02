#!/usr/bin/env bash
# Offline harness for the hierarchical branch/merge model (ADR 0044, issue #4184).
#
# Pure and offline: temporary record, PR and issue fixtures and the pure resolver
# `scripts/ci/branch_model.py`. No network, git writes, clock or live record.
#
# @verify=BM.1 a branch ref resolves to its level and an unknown or task branch is refused
# @verify=BM.2 every PR targets its parent branch
# @verify=BM.3 a project PR merges into its tranche only when it lists every work package with a scenario
# @verify=BM.4 a tranche roll-up merges into main only when every project and tranche dependency is complete
# @verify=BM.5 the needs graph fixes which work packages are ready and which wait
# @verify=BM.6 project and tranche order refuse out-of-order work
# @verify=BM.7 each level has one declared CI plan with no branch-push compile CI and no merge queue below main
# @verify=BM.8 a task never owns a branch or PR and the design record agrees with the module
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "branch_model.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|BM.1|BM.2|BM.3|BM.4|BM.5|BM.6|BM.7|BM.8) ;;
  *) echo "branch_model.sh: unknown scenario $only (want BM.1..BM.8 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/branch_model.py"
A="11111111-1111-4111-8111-111111111111"
B="22222222-2222-4222-8222-222222222222"
C="33333333-3333-4333-8333-333333333333"
D="44444444-4444-4444-8444-444444444444"
E="55555555-5555-4555-8555-555555555555"
F="66666666-6666-4666-8666-666666666666"
H="88888888-8888-4888-8888-888888888888"
WP_OK="11111111"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/branch-model.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

RC=0
run_cli() { # outfile args...
  local outfile="$1"; shift
  local out
  out=$($M "$@" 2>"$outfile.err")
  RC=$?
  printf '%s\n' "$out" >"$outfile"
}

expect_ready() { # outfile label
  local f="$1" label="$2"
  if [ "$RC" -eq 0 ] && grep -Fq '"ready": true' "$f" && grep -Fq '"gaps": []' "$f"; then
    return 0
  fi
  bad "$label: expected ready (rc=$RC): $(head -c 700 "$f")"
  return 1
}

expect_refused() { # outfile code label
  local f="$1" code="$2" label="$3"
  if [ "$RC" -eq 1 ] && grep -Fq "\"code\": \"$code\"" "$f"; then
    return 0
  fi
  bad "$label: expected refusal $code (rc=$RC): $(head -c 700 "$f")"
  return 1
}

expect_field() { # outfile python-expression label
  local f="$1" expr="$2" label="$3"
  if python3 - "$f" "$expr" <<'PY'
import json
import sys

payload = json.load(open(sys.argv[1], encoding="utf-8"))
ok = bool(eval(sys.argv[2], {"p": payload}))  # noqa: S307 — harness assertion over local JSON
raise SystemExit(0 if ok else 1)
PY
  then
    return 0
  fi
  bad "$label: assertion failed: $expr ($(head -c 700 "$f"))"
  return 1
}

# The record fixture: tranche 1 closed, tranche 2 authorised (projects T1, T2), tranche 3 planned
# (project T3), tranche 4 retired (project T4) and a project T0 in tranche 1 (#4677: work is
# admitted in every non-retired tranche, refused in a retired one). T1 has WPs A, B, C (no
# baseline) with A needs B and C needs A; T2 has WPs D and H with a scope baseline naming only D;
# T0 has E; T3 has F. Project T1 needs project T0.
fixture_record() { # outfile [tranche1_state]
  python3 - "$1" "${2:-closed}" <<'PY'
import json, sys

out, t1_state = sys.argv[1], sys.argv[2]
record = {
    "tranches": [
        {"id": "tr1", "number": 1, "name": "Tranche 1", "state": t1_state, "depends_on_tranches": []},
        {"id": "tr2", "number": 2, "name": "Tranche 2", "state": "authorised", "depends_on_tranches": [1],
         "projects": ["T1", "T2"]},
        {"id": "tr3", "number": 3, "name": "Tranche 3", "state": "planned", "depends_on_tranches": [2],
         "projects": ["T3"]},
        {"id": "tr4", "number": 4, "state": "retired", "depends_on_tranches": [],
         "projects": ["T4"]},
    ],
    "projects": [
        {"id": "p0", "key": "T0", "status": "active", "tranche": 1},
        {"id": "p1", "key": "T1", "status": "active", "tranche": 2},
        {"id": "p2", "key": "T2", "status": "active", "tranche": 2},
        {"id": "p3", "key": "T3", "status": "active", "tranche": 3},
        {"id": "p4", "key": "T4", "status": "active", "tranche": 4},
    ],
    "wbs_nodes": [
        {"id": "11111111-1111-4111-8111-111111111111", "kind": "work_package",
         "project_id": "p1", "project_key": "T1", "title": "T1 A", "status": "open", "position": 0},
        {"id": "22222222-2222-4222-8222-222222222222", "kind": "work_package",
         "project_id": "p1", "project_key": "T1", "title": "T1 B", "status": "open", "position": 1},
        {"id": "33333333-3333-4333-8333-333333333333", "kind": "work_package",
         "project_id": "p1", "project_key": "T1", "title": "T1 C", "status": "open", "position": 2},
        {"id": "44444444-4444-4444-8444-444444444444", "kind": "work_package",
         "project_id": "p2", "project_key": "T2", "title": "T2 D", "status": "open", "position": 0},
        {"id": "88888888-8888-4888-8888-888888888888", "kind": "work_package",
         "project_id": "p2", "project_key": "T2", "title": "T2 H (out of scope)", "status": "open",
         "position": 1},
        {"id": "55555555-5555-4555-8555-555555555555", "kind": "work_package",
         "project_id": "p0", "project_key": "T0", "title": "T0 E", "status": "open", "position": 0},
        {"id": "66666666-6666-4666-8666-666666666666", "kind": "work_package",
         "project_id": "p3", "project_key": "T3", "title": "T3 F", "status": "open", "position": 0},
    ],
    "project_baselines": [
        {"id": "bl-t2", "project_id": "p2", "kind": "scope", "approved_by": "owner",
         "taken_by": "pm", "taken_at": "2026-12-26",
         "snapshot": {"frozen": True, "wbs": [{"id": "44444444-4444-4444-8444-444444444444"}]}},
    ],
    "wbs_dependencies": [
        {"from": "11111111-1111-4111-8111-111111111111", "kind": "needs",
         "to": "22222222-2222-4222-8222-222222222222"},
        {"from": "33333333-3333-4333-8333-333333333333", "kind": "needs",
         "to": "11111111-1111-4111-8111-111111111111"},
    ],
    "dependencies": {"edges": [{"from": "T1", "to": "T0", "kind": "needs"}]},
}
json.dump(record, open(out, "w", encoding="utf-8"), indent=1)
PY
}

fixture_record "$tmp/record.json"
fixture_record "$tmp/record-open-dep.json" planned

# ---------------------------------------------------------------- BM.1 branch parsing
s_bm1() {
  local w=1
  run_cli "$tmp/o1" parse "tranche/2-tranche-2"
  expect_field "$tmp/o1" "p['branch']['kind']=='tranche' and p['branch']['number']==2 and p['branch']['ref']=='tranche/2-tranche-2'" "BM.1 tranche parses" || w=0
  run_cli "$tmp/o2" parse "project/T1"
  expect_field "$tmp/o2" "p['branch']['kind']=='project' and p['branch']['project_key']=='T1'" "BM.1 project parses" || w=0
  run_cli "$tmp/o3" parse "wp/T1-11111111-smoke"
  expect_field "$tmp/o3" "p['branch']['kind']=='wp' and p['branch']['project_key']=='T1' and p['branch']['wp8']=='11111111'" "BM.1 wp parses" || w=0
  run_cli "$tmp/o4" parse "main"
  expect_field "$tmp/o4" "p['branch']['kind']=='main'" "BM.1 main parses" || w=0
  run_cli "$tmp/o5" parse "issue/4184-hierarchical-branch-merge-ci"
  expect_field "$tmp/o5" "p['branch']['kind']=='legacy_issue' and p['branch']['issue']==4184" "BM.1 legacy issue parses" || w=0
  run_cli "$tmp/o6" parse "feature/not-a-hierarchy-branch"
  expect_refused "$tmp/o6" "unknown_branch_shape" "BM.1 unknown shape refused" || w=0
  run_cli "$tmp/o7" parse "task/do-a-thing"
  expect_field "$tmp/o7" "p['branch']['kind']=='task'" "BM.1 task branch is named" || w=0
  [ "$w" -eq 1 ] && ok "BM.1 branch refs resolve to their level; unknown and task shapes are named"
}

# ---------------------------------------------------------------- BM.2 PR target
s_bm2() {
  local w=1
  run_cli "$tmp/o1" target --record "$tmp/record.json" --head "wp/T1-11111111-smoke" --base "project/T1"
  expect_ready "$tmp/o1" "BM.2 wp -> project" || w=0
  expect_field "$tmp/o1" "p['expected_base']['ref']=='project/T1'" "BM.2 expected base names project/T1" || w=0
  run_cli "$tmp/o2" target --record "$tmp/record.json" --head "project/T1" --base "tranche/2-tranche-2"
  expect_ready "$tmp/o2" "BM.2 project -> its tranche" || w=0
  run_cli "$tmp/o3" target --record "$tmp/record.json" --head "tranche/2-tranche-2" --base "main"
  expect_ready "$tmp/o3" "BM.2 tranche -> main" || w=0
  run_cli "$tmp/o4" target --record "$tmp/record.json" --head "wp/T1-11111111-smoke" --base "main"
  expect_refused "$tmp/o4" "wrong_base" "BM.2 wp -> main refused" || w=0
  run_cli "$tmp/o5" target --record "$tmp/record.json" --head "project/T1" --base "main"
  expect_refused "$tmp/o5" "wrong_base" "BM.2 project -> main refused" || w=0
  run_cli "$tmp/o6" target --record "$tmp/record.json" --head "project/T1" --base "tranche/3-tranche-3"
  expect_refused "$tmp/o6" "project_tranche_mismatch" "BM.2 project -> wrong tranche refused" || w=0
  run_cli "$tmp/o7" target --record "$tmp/record.json" --head "tranche/2-tranche-2" --base "project/T1"
  expect_refused "$tmp/o7" "wrong_base" "BM.2 tranche -> project refused" || w=0
  run_cli "$tmp/o8" target --record "$tmp/record.json" --head "task/do-a-thing" --base "project/T1"
  expect_refused "$tmp/o8" "task_branch_forbidden" "BM.2 task branch refused" || w=0
  run_cli "$tmp/o9" target --record "$tmp/record.json" --head "issue/4184-x" --base "main"
  expect_ready "$tmp/o9" "BM.2 legacy issue -> main" || w=0
  run_cli "$tmp/o10" target --record "$tmp/record.json" --head "wp/T1-11111111-smoke" --base "project/T1" --created-at 2026-12-31T10:59:59Z
  expect_ready "$tmp/o10" "BM.2 a package PR from before the change may finish" || w=0
  for late in 2026-12-31T11:00:00Z ""; do
    run_cli "$tmp/o11" target --record "$tmp/record.json" --head "wp/T1-11111111-smoke" --base "project/T1" --created-at "$late"
    expect_refused "$tmp/o11" "package_pr_retired" "BM.2 a package PR of '$late' refused" || w=0
  done
  [ "$w" -eq 1 ] && ok "BM.2 every PR targets its parent branch; wrong targets are named"
}

# ---------------------------------------------------------------- BM.3 project roll-up
# One entry of the package list per id, each with its own scenario.
package_body() { # marker id...
  printf '%s\n\n## Parts and acceptance criteria\n' "$1"; shift
  local id
  for id in "$@"; do
    printf '\n### `wp:%s` x\n\n@verify=S.%s\nScenario: x\n  Given a\n  When b\n  Then c\n' "$id" "${id%%-*}"
  done
}

s_bm3() {
  local w=1 rollup="rollup --record $tmp/record.json --base tranche/2-tranche-2"
  package_body 'Rolls-up: project T1' "$A" "$B" "$C" >"$tmp/body-ok.md"
  package_body 'Rolls-up: project T1' "$B" >"$tmp/body-one.md"
  package_body 'Closes #4184' "$A" "$B" "$C" >"$tmp/body-nomarker.md"
  package_body 'Rolls-up: project T2' "$D" >"$tmp/body-t2.md"
  package_body 'Rolls-up: project T2' "$D" "$H" >"$tmp/body-t2-wide.md"
  printf 'Rolls-up: project T1\n' >"$tmp/body-bare.md"
  run_cli "$tmp/o1" $rollup --head project/T1 --body "$tmp/body-one.md"
  expect_refused "$tmp/o1" "package_missing" "BM.3 an unlisted package refused" || w=0
  expect_field "$tmp/o1" "any('$A' in g['message'] for g in p['gaps']) and any('$C' in g['message'] for g in p['gaps'])" "BM.3 gaps name the unlisted packages" || w=0
  run_cli "$tmp/o2" $rollup --head project/T1 --body "$tmp/body-ok.md"
  expect_ready "$tmp/o2" "BM.3 all listed, none accepted yet: ready" || w=0
  run_cli "$tmp/o3" $rollup --head project/T1 --body "$tmp/body-nomarker.md"
  expect_refused "$tmp/o3" "rollup_marker_missing" "BM.3 marker required" || w=0
  run_cli "$tmp/o4" $rollup --head project/T2 --body "$tmp/body-t2.md"
  expect_ready "$tmp/o4" "BM.3 scope baseline covers T2 (H out of scope not asked for)" || w=0
  run_cli "$tmp/o5" $rollup --head project/T2 --body "$tmp/body-t2-wide.md"
  expect_refused "$tmp/o5" "package_unknown" "BM.3 a package outside the scope refused" || w=0
  run_cli "$tmp/o6" $rollup --head project/T1 --accepted "$A,$B,$C" --body "$tmp/body-bare.md"
  expect_refused "$tmp/o6" "package_list_empty" "BM.3 no list refused, also when all are accepted" || w=0
  run_cli "$tmp/o7" $rollup --head project/T1 --accepted "$A,$B,$C"
  expect_refused "$tmp/o7" "package_list_empty" "BM.3 no body refused" || w=0
  [ "$w" -eq 1 ] && ok "BM.3 a project PR lists every scoped work package with a scenario and carries the marker"
}

# ---------------------------------------------------------------- BM.4 tranche roll-up
s_bm4() {
  local w=1
  printf 'Rolls-up: tranche 2\n' >"$tmp/body-ok.md"
  run_cli "$tmp/o1" rollup --record "$tmp/record.json" --head "tranche/2-tranche-2" --base "main" --body "$tmp/body-ok.md"
  expect_refused "$tmp/o1" "tranche_incomplete" "BM.4 incomplete projects refused" || w=0
  run_cli "$tmp/o2" rollup --record "$tmp/record.json" --head "tranche/2-tranche-2" --base "main" --accepted "$A,$B,$C" --body "$tmp/body-ok.md"
  expect_refused "$tmp/o2" "tranche_incomplete" "BM.4 T2 incomplete refused" || w=0
  expect_field "$tmp/o2" "any('project T2' in g['message'] for g in p['gaps'])" "BM.4 gap names project T2" || w=0
  run_cli "$tmp/o3" rollup --record "$tmp/record.json" --head "tranche/2-tranche-2" --base "main" --accepted "$A,$B,$C,$D" --body "$tmp/body-ok.md"
  expect_ready "$tmp/o3" "BM.4 all projects complete and dependency closed ready" || w=0
  run_cli "$tmp/o4" rollup --record "$tmp/record-open-dep.json" --head "tranche/2-tranche-2" --base "main" --accepted "$A,$B,$C,$D" --body "$tmp/body-ok.md"
  expect_refused "$tmp/o4" "tranche_dependency_open" "BM.4 open tranche dependency refused" || w=0
  # Several tranches are open at once. Only a recorded dependency holds one back, never a lower number.
  printf 'Rolls-up: tranche 3\n' >"$tmp/body-3.md"
  python3 - "$tmp/record-open-dep.json" "$tmp/record-side.json" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1], encoding="utf-8"))
for row in rec["tranches"]:
    row["state"] = "authorised"
    row["depends_on_tranches"] = []
json.dump(rec, open(sys.argv[2], "w", encoding="utf-8"))
PY
  run_cli "$tmp/o5" rollup --record "$tmp/record-side.json" --head "tranche/3-tranche-3" --base "main" --accepted "$F" --body "$tmp/body-3.md"
  expect_ready "$tmp/o5" "BM.4 a tranche closes beside open tranches with a lower number" || w=0
  run_cli "$tmp/o6" rollup --record "$tmp/record-side.json" --head "tranche/2-tranche-2" --base "main" --accepted "$A,$B,$C,$D" --body "$tmp/body-ok.md"
  expect_ready "$tmp/o6" "BM.4 and so does another one at the same time" || w=0
  # A project finds its tranche by its programme and its number.
  python3 - "$tmp/record-side.json" "$tmp/record-two.json" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1], encoding="utf-8"))
for row in rec["tranches"] + rec["projects"]:
    row["programme_id"] = "first"
rec["tranches"].append({"id": "x2", "number": 2, "name": "Other", "state": "authorised", "programme_id": "second"})
rec["projects"].append({"id": "x", "key": "X1", "status": "active", "tranche": 2, "programme_id": "second"})
json.dump(rec, open(sys.argv[2], "w", encoding="utf-8"))
PY
  python3 - "$tmp/record-two.json" <<'PY' || { bad "BM.4 a project goes to the tranche of its own programme"; w=0; }
import json, sys
sys.path.insert(0, "scripts/ci")
import branch_model
rec = json.load(open(sys.argv[1], encoding="utf-8"))
def codes(head, base):
    return [gap.code for gap in branch_model.pr_target_gaps(head, base, rec)]
assert codes("project/X1", "tranche/2-other") == [], codes("project/X1", "tranche/2-other")
assert codes("project/X1", "tranche/2-tranche-2") == ["tranche_name_wrong"]
assert codes("project/T2", "tranche/2-tranche-2") == []
assert codes("project/T2", "tranche/2-other") == ["tranche_name_wrong"]
PY
  [ "$w" -eq 1 ] && ok "BM.4 tranche roll-up waits for every project and tranche dependency"
}

# ---------------------------------------------------------------- BM.5 needs order
s_bm5() {
  local w=1
  run_cli "$tmp/o1" order --record "$tmp/record.json" --project T1
  expect_field "$tmp/o1" "[x['id'] for x in p['ready_work_packages']]==['$B']" "BM.5 only B ready with nothing accepted" || w=0
  expect_field "$tmp/o1" "any(x['id']=='$A' and x['waiting_on']==['$B'] for x in p['blocked_work_packages'])" "BM.5 A blocked on B" || w=0
  expect_field "$tmp/o1" "any(x['id']=='$C' and x['waiting_on']==['$A'] for x in p['blocked_work_packages'])" "BM.5 C blocked on A" || w=0
  expect_field "$tmp/o1" "p['topological_order']['order']==['$B','$A','$C']" "BM.5 topological order is B, A, C" || w=0
  run_cli "$tmp/o2" order --record "$tmp/record.json" --project T1 --accepted "$B"
  expect_field "$tmp/o2" "[x['id'] for x in p['ready_work_packages']]==['$A']" "BM.5 with B accepted only A is ready" || w=0
  [ "$w" -eq 1 ] && ok "BM.5 the needs graph fixes ready, blocked and the deterministic order"
}

# ---------------------------------------------------------------- BM.6 project and tranche order
s_bm6() {
  local w=1
  run_cli "$tmp/o1" order --record "$tmp/record.json" --project T1
  expect_refused "$tmp/o1" "project_dependency_open" "BM.6 T1 waits for T0" || w=0
  run_cli "$tmp/o2" order --record "$tmp/record.json" --project T1 --accepted "$E"
  expect_ready "$tmp/o2" "BM.6 T1 ready once T0 complete" || w=0
  run_cli "$tmp/o3" order --record "$tmp/record.json" --project T4
  expect_refused "$tmp/o3" "sequencing_tranche" "BM.6 project in a retired tranche refused" || w=0
  run_cli "$tmp/o4" order --record "$tmp/record.json" --tranche 2
  expect_ready "$tmp/o4" "BM.6 active tranche 2 with closed dependency is ordered" || w=0
  run_cli "$tmp/o5" order --record "$tmp/record.json" --tranche 3
  expect_refused "$tmp/o5" "tranche_dependency_open" "BM.6 tranche 3 waits for tranche 2" || w=0
  run_cli "$tmp/o6" order --record "$tmp/record.json" --tranche 4
  expect_refused "$tmp/o6" "tranche_not_active" "BM.6 a retired tranche is not work-authorised" || w=0
  [ "$w" -eq 1 ] && ok "BM.6 project and tranche order refuse out-of-order work"
}

# ---------------------------------------------------------------- BM.7 CI plan per level
s_bm7() {
  local w=1
  run_cli "$tmp/o1" ci --head "wp/T1-11111111-smoke" --event push
  expect_field "$tmp/o1" "p['workflow'] is None and p.get('runs')==0 and p['required_contexts']==[]" "BM.7 wp push runs no compile CI (preflight is manual dispatch only)" || w=0
  run_cli "$tmp/o1b" ci --head "issue/7-demo" --event push
  expect_field "$tmp/o1b" "p['workflow'] is None and p.get('runs')==0 and p['required_contexts']==[]" "BM.7 legacy issue push runs no compile CI" || w=0
  run_cli "$tmp/o2" ci --head "wp/T1-11111111-smoke" --event pull_request
  expect_field "$tmp/o2" "p['workflow']=='pr-static.yml' and p['base']=='project/T1' and p['merge_queue'] is False and p['merge_method']=='squash' and p['required_contexts']==[] and p['merge_group_runs']==0" "BM.7 wp PR plan against the project branch" || w=0
  run_cli "$tmp/o3" ci --head "project/T1" --event pull_request
  expect_field "$tmp/o3" "p['base']=='tranche/<n>-<slug>' and p['merge_queue'] is False and 'branch-model' in p['required_contexts'] and p['budget_runs']==1" "BM.7 project roll-up plan" || w=0
  run_cli "$tmp/o4" ci --head "tranche/2-tranche-2" --event pull_request
  expect_field "$tmp/o4" "p['base']=='main' and p['merge_queue'] is True and p['merge_group_runs']==1 and p['push_main_runs']==1 and 'branch-model' in p['required_contexts']" "BM.7 tranche PR plan to main" || w=0
  run_cli "$tmp/o5" ci --head "project/T1" --event push
  expect_field "$tmp/o5" "p['runs']==0 and p['workflow'] is None" "BM.7 no push CI on project branch" || w=0
  run_cli "$tmp/o6" ci --head "tranche/2-tranche-2" --event push
  expect_field "$tmp/o6" "p['runs']==0 and p['workflow'] is None" "BM.7 no push CI on tranche branch" || w=0
  run_cli "$tmp/o7" ci --head "tranche/2-tranche-2" --event merge
  expect_field "$tmp/o7" "p['queue'] is True and p['merge_group_runs']==1" "BM.7 tranche merge uses the main queue" || w=0
  run_cli "$tmp/o8" ci --head "main" --event push
  expect_field "$tmp/o8" "p['push_main_runs']==1 and p['proven_push_skip'] is True" "BM.7 main push validation" || w=0
  [ "$w" -eq 1 ] && ok "BM.7 each level has one declared CI plan with no merge queue below main"
}

# ---------------------------------------------------------------- BM.8 PR-as-commit + design record
s_bm8() {
  local w=1
  cat >"$tmp/issues.json" <<JSON
[{"number": 5001, "title": "task", "labels": ["task", "wp:$A"]}]
JSON
  cat >"$tmp/pr-task-branch.json" <<JSON
{"number": 6001, "head_ref": "task/do-a-thing", "body": "Closes #5001"}
JSON
  run_cli "$tmp/o1" task --pr "$tmp/pr-task-branch.json" --issues "$tmp/issues.json"
  expect_refused "$tmp/o1" "task_branch_forbidden" "BM.8 task branch refused" || w=0
  expect_refused "$tmp/o1" "task_pr_forbidden" "BM.8 task PR refused" || w=0
  cat >"$tmp/pr-task-close.json" <<JSON
{"number": 6002, "head_ref": "wp/T1-11111111-smoke", "body": "Closes #5001"}
JSON
  run_cli "$tmp/o2" task --pr "$tmp/pr-task-close.json" --issues "$tmp/issues.json"
  expect_refused "$tmp/o2" "task_pr_forbidden" "BM.8 PR closing a task issue refused" || w=0
  # A second PR naming the same work package is refused by work_package_lineage.multiplicity_gaps.
  if python3 -I - "$A" <<'PY'
import sys
sys.path.insert(0, "scripts/ci")
import work_package_lineage as lineage

wp = sys.argv[1]
pr = {"number": 6003, "head_ref": "wp/T1-11111111-smoke", "body": "Closes #1", "labels": [f"wp:{wp}"]}
other = {"number": 5999, "state": "OPEN", "head_ref": "wp/T1-11111111-other", "body": "", "labels": [f"wp:{wp}"]}
gaps = lineage.multiplicity_gaps({"wp_id": wp}, pr, [], [other])
raise SystemExit(0 if any(g.code == "duplicate_work_package_pr" for g in gaps) else 1)
PY
  then
    :
  else
    bad "BM.8 second work-package PR not refused duplicate_work_package_pr"
    w=0
  fi
  for f in docs/decisions/0044-hierarchical-branch-merge-ci.md docs/plans/hierarchical-branch-merge-ci.md; do
    if [ ! -f "$f" ]; then
      bad "BM.8 $f missing"
      w=0
    fi
  done
  if [ -f docs/plans/hierarchical-branch-merge-ci.md ]; then
    for needle in "branch_model.py" "ci-public.yml" "preflight.yml" ".claude/hooks/block-unissued-pr.py" "Rolls-up"; do
      if ! grep -Fq "$needle" docs/plans/hierarchical-branch-merge-ci.md; then
        bad "BM.8 design doc does not name $needle"
        w=0
      fi
    done
  fi
  if [ -f docs/decisions/0044-hierarchical-branch-merge-ci.md ]; then
    for needle in "tranche/<n>-<slug>" "project/<KEY>" "wp/<project-key>-<wp8>-<slug>"; do
      if ! grep -Fq "$needle" docs/decisions/0044-hierarchical-branch-merge-ci.md; then
        bad "BM.8 ADR does not name $needle"
        w=0
      fi
    done
  fi
  if ! grep -Fq 'job_fixture branch_model scripts/ci/tests/branch_model.sh' scripts/ci/early-gate.sh; then
    bad "BM.8 early-gate.sh does not run the branch_model fixture"
    w=0
  fi
  ids="$(grep -o '@verify=BM\.[0-9]*' scripts/ci/tests/branch_model.sh | sed 's/@verify=//' | sort -u | tr '\n' ' ')"
  if [ "$ids" != "BM.1 BM.2 BM.3 BM.4 BM.5 BM.6 BM.7 BM.8 " ]; then
    bad "BM.8 harness header declares unexpected ids: $ids"
    w=0
  fi
  if [ -f scripts/ci/branch_model.py ] && ! python3 -I scripts/ci/branch_model.py --self-test >/dev/null; then
    bad "BM.8 branch_model.py --self-test failed"
    w=0
  fi
  [ "$w" -eq 1 ] && ok "BM.8 task never owns a branch or PR; ADR, design, harness and wiring agree"
}

for id in BM.1 BM.2 BM.3 BM.4 BM.5 BM.6 BM.7 BM.8; do
  wants "$id" || continue
  case "$id" in
    BM.1) s_bm1 ;;
    BM.2) s_bm2 ;;
    BM.3) s_bm3 ;;
    BM.4) s_bm4 ;;
    BM.5) s_bm5 ;;
    BM.6) s_bm6 ;;
    BM.7) s_bm7 ;;
    BM.8) s_bm8 ;;
  esac
done
if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
