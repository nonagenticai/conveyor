#!/usr/bin/env bash
# Offline harness for the GitHub Projects v2 board projection and sync (ADR 0043, issue #3830).
#
# Pure and offline: fixtures under scripts/ci/tests/fixtures/project_board/, the committed A3
# plan and scripts/ci/project_board.py. No network, no git write, no clock, no live board.
#
# @verify=PB.1 one conveyor project projects to one board with the required fields and lineage states
# @verify=PB.2 the programme board mode is configurable
# @verify=PB.3 the projection never invents state, owner or acceptance
# @verify=PB.4 the sync plan is idempotent and minimal
# @verify=PB.5 the sync emits the Projects v2 GraphQL mutations for each field type
# @verify=PB.6 a missing token or a create-required Projects permission fails closed with the exact grant
# @verify=PB.7 the workflow mints the ci-bot App token, falls back to the secret, defaults to projects and fails closed without a token
# @verify=PB.8 the committed A3 plan projects 85 projects, 14 tranches and 310 work packages honestly
# @verify=PB.9 the board layout document names the layout, fields, states, token grants and the projects workflow default
# @verify=PB.10 gh_runner retries a transient transport failure and raises a non-transient failure at once
# @verify=PB.11 a draft item created before an interrupted sync is resumed by title, not duplicated
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "project_board.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|PB.1|PB.2|PB.3|PB.4|PB.5|PB.6|PB.7|PB.8|PB.9|PB.10|PB.11) ;;
  *) echo "project_board.sh: unknown scenario $only (want PB.1..PB.11)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

M="python3 scripts/ci/project_board.py"
FIX="scripts/ci/tests/fixtures/project_board"
A3="docs/plans/architecture/a3-remediation-plan.json"
WPS_OK="11111111-1111-4111-8111-111111111111"
WPS_DELIV="22222222-2222-4222-8222-222222222222"
WPS_MERGED="33333333-3333-4333-8333-333333333333"
WPS_BARE="44444444-4444-4444-8444-444444444444"
WPS_NEEDS="55555555-5555-4555-8555-555555555555"
WPS_ACCEPTED="66666666-6666-4666-8666-666666666666"
WPS_CANCELLED="88888888-8888-4888-8888-888888888888"
WPS_OTHER="77777777-7777-4777-8777-777777777777"
tmp=$(mktemp -d)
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

expect_field() { # file python-expr label
  local f="$1" expr="$2" label="$3"
  if python3 - "$f" "$expr" <<'PY'
import json, sys
payload = json.load(open(sys.argv[1], encoding="utf-8"))
safe = {
    "len": len, "sorted": sorted, "any": any, "all": all, "set": set, "sum": sum,
    "str": str, "int": int, "float": float, "bool": bool, "list": list, "dict": dict,
    "min": min, "max": max,
}
ok = bool(eval(sys.argv[2], {"__builtins__": safe, "p": payload}))
sys.exit(0 if ok else 1)
PY
  then
    return 0
  fi
  bad "$label: $(head -c 400 "$f")"
  return 1
}

# ---------------------------------------------------------------- PB.1
if wants PB.1; then
  pb1=1
  run_cli "$tmp/t1.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/t1.json" \
      "p['schema'] == 'github-project-board-bundle/v1' and p['mode'] == 'projects' and len(p['boards']) == 1" \
      "PB.1 bundle envelope" || pb1=0
    expect_field "$tmp/t1.json" \
      "p['boards'][0]['name'] == 'T1 — Fixture programme project' and p['boards'][0]['tranche'] == 2 and len(p['boards'][0]['items']) == 7" \
      "PB.1 one board for the project and its 7 work packages" || pb1=0
    expect_field "$tmp/t1.json" \
      "p['fields'] == ['Project','Tranche','Work package','Delivery PR','PR link','State','Owner','Acceptance','Merge SHA','Scenarios','Tasks']" \
      "PB.1 board fields include PR link, Owner and Acceptance" || pb1=0
    expect_field "$tmp/t1.json" \
      "all(i['id'] != '$WPS_OTHER' for i in p['boards'][0]['items'])" \
      "PB.1 another project's items are excluded" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_OK' and i['fields']['State'] == 'Ready' and i['fields']['Owner'] == 'alice' and i['owner_source'] == 'wbs_node.owner' and i['fields']['Project'] == 'T1' and i['fields']['Tranche'] == 2 and i['fields']['PR link'] is None and i['fields']['Delivery PR'] is None and i['fields']['Merge SHA'] is None and 'the smoke scenario passes' in i['fields']['Acceptance'] and '0/1 scenarios' in i['fields']['Acceptance'] and i['fields']['Tasks'] == 0 for i in p['boards'][0]['items'])" \
      "PB.1 Ready work package with record owner and acceptance" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_DELIV' and i['fields']['State'] == 'In delivery' and i['fields']['Owner'] == 'bob' and i['owner_source'] == 'delivery_pr.author' and i['fields']['Delivery PR'] == 4001 and i['fields']['PR link'] == 'https://github.com/nonagenticai/conveyor/pull/4001' and i['fields']['Tasks'] == 1 and i['fields']['Scenarios'] == '1/1' and i['anchor_issue'] == 5001 and i['tasks'][0]['number'] == 5002 and i['tasks'][0]['parent'] == 5001 for i in p['boards'][0]['items'])" \
      "PB.1 In delivery work package with PR link, author owner, anchor and task" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_MERGED' and i['fields']['State'] == 'Blocked' and i['fields']['Merge SHA'] == 'abc1234' and i['fields']['Owner'] == 'carol' and i['fields']['Delivery PR'] == 4002 for i in p['boards'][0]['items'])" \
      "PB.1 merged-awaiting-acceptance is Blocked with merge SHA" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_NEEDS' and i['fields']['State'] == 'Blocked' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_ACCEPTED' and i['fields']['State'] == 'Accepted' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_CANCELLED' and i['fields']['State'] == 'Cancelled' for i in p['boards'][0]['items'])" \
      "PB.1 all five lineage states pass through" || pb1=0
    expect_field "$tmp/t1.json" \
      "p['boards'][0]['counts']['states'] == {'Accepted': 1, 'Blocked': 2, 'Cancelled': 1, 'In delivery': 1, 'Ready': 2}" \
      "PB.1 board state counts" || pb1=0
  else
    bad "PB.1 T1 projection failed (rc=$RC): $(head -c 400 "$tmp/t1.json.err")"; pb1=0
  fi
  run_cli "$tmp/t0.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T0 --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/t0.json" \
      "len(p['boards']) == 1 and len(p['boards'][0]['items']) == 1 and p['boards'][0]['items'][0]['id'] == '$WPS_OTHER' and p['boards'][0]['items'][0]['fields']['Project'] == 'T0' and p['boards'][0]['items'][0]['anchor_issue'] == 5017 and p['boards'][0]['items'][0]['fields']['State'] == 'Ready'" \
      "PB.1 other-project board isolation" || pb1=0
  else
    bad "PB.1 T0 projection failed (rc=$RC): $(head -c 400 "$tmp/t0.json.err")"; pb1=0
  fi
  [ "$pb1" -eq 1 ] && ok "PB.1 one conveyor project projects to one board with Project, Tranche, Work package, PR link, State, Owner and Acceptance, using the lineage state derivation and excluding another project"
fi

# ---------------------------------------------------------------- PB.2
if wants PB.2; then
  pb2=1
  run_cli "$tmp/prog.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --mode programme --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/prog.json" \
      "p['mode'] == 'programme' and p['name'] == 'conveyor programme' and len(p['groups']) == 2 and len(p['items']) == 8" \
      "PB.2 programme board grouping" || pb2=0
    expect_field "$tmp/prog.json" \
      "[g['project_key'] for g in p['groups']] == ['T0', 'T1'] and p['groups'][0]['tranche'] == 0 and p['groups'][1]['tranche'] == 2 and p['groups'][1]['work_packages'] == 7" \
      "PB.2 project groups carry tranche and work-package counts" || pb2=0
    expect_field "$tmp/prog.json" \
      "all(i['fields']['Project'] in ('T0', 'T1') for i in p['items']) and any(i['fields']['Project'] == 'T1' and i['id'] == '$WPS_DELIV' and i['fields']['State'] == 'In delivery' for i in p['items'])" \
      "PB.2 every item carries its Project field" || pb2=0
    expect_field "$tmp/prog.json" \
      "p['counts']['projects'] == 2 and p['counts']['tranches'] == 2 and p['counts']['work_packages'] == 8" \
      "PB.2 programme board counts" || pb2=0
    if grep -q '"mode": "programme"' "$tmp/prog.json"; then :; else bad "PB.2 mode"; pb2=0; fi
  else
    bad "PB.2 programme mode failed (rc=$RC): $(head -c 400 "$tmp/prog.json.err")"; pb2=0
  fi
  run_cli "$tmp/default.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/default.json" \
      "p['mode'] == 'projects' and len(p['boards']) == 2 and sorted(b['project_key'] for b in p['boards']) == ['T0', 'T1']" \
      "PB.2 default mode is one board per conveyor project" || pb2=0
  else
    bad "PB.2 default mode failed (rc=$RC)"; pb2=0
  fi
  [ "$pb2" -eq 1 ] && ok "PB.2 the programme board mode groups every project on one board with a Project field while the default remains one board per project"
fi

# ---------------------------------------------------------------- PB.3
if wants PB.3; then
  pb3=1
  run_cli "$tmp/t1b.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/t1b.json" \
      "any(i['id'] == '$WPS_BARE' and i['fields']['State'] == 'Ready' and i['fields']['Owner'] is None and i['owner_source'] is None and i['fields']['Acceptance'] is None and i['fields']['PR link'] is None and i['fields']['Merge SHA'] is None and i['fields']['Delivery PR'] is None and i['fields']['Scenarios'] == '0/0' for i in p['boards'][0]['items'])" \
      "PB.3 bare work package has null owner, acceptance, PR link and merge SHA" || pb3=0
    expect_field "$tmp/t1b.json" \
      "any(i['id'] == '$WPS_ACCEPTED' and i['fields']['Owner'] is None and i['fields']['PR link'] is None and i['fields']['Merge SHA'] is None for i in p['boards'][0]['items'])" \
      "PB.3 no owner invented for an accepted work package" || pb3=0
    expect_field "$tmp/t1b.json" \
      "any(i['id'] == '$WPS_DELIV' and i['owner_source'] == 'delivery_pr.author' and i['fields']['Owner'] == 'bob' for i in p['boards'][0]['items'])" \
      "PB.3 owner comes from the delivery PR author when the record carries none" || pb3=0
    expect_field "$tmp/t1b.json" \
      "any(i['id'] == '$WPS_MERGED' and i['acceptance']['source'] == 'wbs_node.scenarios' and i['acceptance']['scenarios_evidenced'] == 1 and i['acceptance']['scenarios_total'] == 1 for i in p['boards'][0]['items'])" \
      "PB.3 acceptance counts come from the WBS scenario list and PR evidence" || pb3=0
  else
    bad "PB.3 projection failed (rc=$RC)"; pb3=0
  fi
  [ "$pb3" -eq 1 ] && ok "PB.3 the projection never invents state, owner or acceptance: every value is sourced from the record, the WBS node or the delivery PR author and null otherwise"
fi

# ---------------------------------------------------------------- PB.4
if wants PB.4; then
  pb4=1
  run_cli "$tmp/board1.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    run_cli "$tmp/plan_empty.json" --sync-plan --board-file "$tmp/board1.json" \
      --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_empty.json" \
        "p['schema'] == 'github-project-board-sync/v1' and p['changed'] is True and p['project']['action'] == 'reuse' and p['project']['id'] == 'PVT_x'" \
        "PB.4 first plan against an empty board is a change" || pb4=0
      expect_field "$tmp/plan_empty.json" \
        "len(p['changes']['create_fields']) == 11 and len(p['changes']['create_items']) == 2 and len(p['changes']['create_drafts']) == 5" \
        "PB.4 missing fields, content items and drafts are planned" || pb4=0
      expect_field "$tmp/plan_empty.json" \
        "sorted((i['content']['kind'], i['content']['number']) for i in p['changes']['create_items']) == [('issue', 5001), ('pull_request', 4002)]" \
        "PB.4 anchor issue and delivery PR become content items" || pb4=0
    else
      bad "PB.4 empty plan failed (rc=$RC): $(head -c 400 "$tmp/plan_empty.json.err")"; pb4=0
    fi
    # Synthesise the state the first sync would produce, then assert idempotency.
    python3 - "$tmp/board1.json" "$tmp/existing.json" "$WPS_BARE" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
bundle = json.load(open(sys.argv[1]))
desired = PB.desired_board(bundle=bundle)
fields = {}
for idx, spec in enumerate(PB.FIELD_SPECS):
    options = {o["name"]: f"OPT_{spec['name']}_{o['name']}" for o in spec.get("options") or []}
    fields[spec["name"]] = {"id": f"F{idx}", "data_type": spec["data_type"], "options": options}
items = []
for idx, item in enumerate(desired["items"]):
    items.append({
        "item_id": f"I{idx}",
        "content": {"content_type": "draft", "number": None, "title": item["draft_title"]},
        "fields": {k: v for k, v in item["fields"].items() if v is not None},
    })
existing = {
    "project": {"id": "PVT_x", "title": desired["name"], "number": 1, "public": False},
    "fields": fields,
    "items": items,
}
json.dump(existing, open(sys.argv[2], "w"), indent=1)
PY
    run_cli "$tmp/plan_second.json" --sync-plan --board-file "$tmp/board1.json" \
      --existing "$tmp/existing.json" --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_second.json" \
        "p['changed'] is False and p['mutations'] == [] and p['changes']['unchanged_items'] == 7 and p['changes']['extras'] == []" \
        "PB.4 second run over the produced state has zero changes" || pb4=0
    else
      bad "PB.4 second plan failed (rc=$RC)"; pb4=0
    fi
    # Change one value, add one stale extra item -> exactly one update, extra reported only.
    python3 - "$tmp/existing.json" "$tmp/existing_changed.json" "$WPS_BARE" "$WPS_DELIV" <<'PY'
import json, sys
ex = json.load(open(sys.argv[1]))
for item in ex["items"]:
    if item["fields"].get("Work package") == sys.argv[4]:
        item["fields"]["State"] = "Ready"  # desired is In delivery -> exactly one update
    if item["fields"].get("Work package") == sys.argv[3]:
        item["fields"]["Owner"] = "ghost"
ex["items"].append({
    "item_id": "I_EXTRA",
    "content": {"content_type": "draft", "number": None, "title": "stale extra"},
    "fields": {"Work package": "99999999-9999-4999-8999-999999999999"},
})
json.dump(ex, open(sys.argv[2], "w"), indent=1)
PY
    run_cli "$tmp/plan_third.json" --sync-plan --board-file "$tmp/board1.json" \
      --existing "$tmp/existing_changed.json" --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_third.json" \
        "p['changed'] is True and len(p['changes']['update_values']) == 1 and p['changes']['update_values'][0]['field'] == 'State' and p['changes']['update_values'][0]['to'] == 'In delivery'" \
        "PB.4 one changed value is exactly one update" || pb4=0
      expect_field "$tmp/plan_third.json" \
        "len(p['changes']['clear_values']) == 1 and p['changes']['clear_values'][0]['field'] == 'Owner' and p['changes']['clear_values'][0]['item_key'] == '$WPS_BARE'" \
        "PB.4 a value that became null is cleared" || pb4=0
      expect_field "$tmp/plan_third.json" \
        "len(p['changes']['extras']) == 1 and p['changes']['extras'][0]['item_id'] == 'I_EXTRA' and all(m['op'] not in ('deleteProjectV2Item',) for m in p['mutations'])" \
        "PB.4 stale extra item is reported, never deleted" || pb4=0
      expect_field "$tmp/plan_third.json" \
        "len(p['mutations']) == 2 and {m['op'] for m in p['mutations']} == {'updateProjectV2ItemFieldValue', 'clearProjectV2ItemFieldValue'}" \
        "PB.4 third-run mutation count matches the two field changes" || pb4=0
    else
      bad "PB.4 third plan failed (rc=$RC)"; pb4=0
    fi
    # A public board is refused; a single-select missing an option is an unresolved error.
    python3 - "$tmp/existing.json" "$tmp/existing_public.json" "$tmp/existing_noopt.json" <<'PY'
import json, sys
ex = json.load(open(sys.argv[1]))
pub = json.loads(json.dumps(ex))
pub["project"]["public"] = True
json.dump(pub, open(sys.argv[2], "w"), indent=1)
noopt = json.loads(json.dumps(ex))
noopt["fields"]["State"]["options"].pop("Cancelled")
json.dump(noopt, open(sys.argv[3], "w"), indent=1)
PY
    run_cli "$tmp/plan_public.json" --sync-plan --board-file "$tmp/board1.json" \
      --existing "$tmp/existing_public.json" --project-id PVT_x --json
    if [ "$RC" -eq 1 ] && grep -Fq "PUBLIC" "$tmp/plan_public.json" \
      && grep -Fq "refusing to write" "$tmp/plan_public.json"; then
      :
    else
      bad "PB.4 public board was not refused (rc=$RC)"; pb4=0
    fi
    run_cli "$tmp/plan_noopt.json" --sync-plan --board-file "$tmp/board1.json" \
      --existing "$tmp/existing_noopt.json" --project-id PVT_x --json
    if [ "$RC" -eq 1 ] && grep -Fq '"field": "State"' "$tmp/plan_noopt.json" \
      && grep -Fq '"missing": [' "$tmp/plan_noopt.json"; then
      :
    else
      bad "PB.4 missing single-select option was not refused (rc=$RC)"; pb4=0
    fi
  else
    bad "PB.4 board projection failed (rc=$RC)"; pb4=0
  fi
  [ "$pb4" -eq 1 ] && ok "PB.4 the sync plan is idempotent and minimal: empty board creates, identical state changes nothing, one changed value is one update, null clears, stale extras are reported only, and a public board or missing option is refused"
fi

# ---------------------------------------------------------------- PB.5
if wants PB.5; then
  pb5=1
  run_cli "$tmp/board5.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    run_cli "$tmp/plan_create.json" --sync-plan --board-file "$tmp/board5.json" --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_create.json" \
        "p['project']['action'] == 'create' and p['mutations'][0]['op'] == 'createProjectV2' and p['mutations'][0]['variables']['title'] == 'T1 — Fixture programme project'" \
        "PB.5 createProjectV2 is the first mutation for an absent board" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'createProjectV2Field' and m['variables']['name'] == 'State' and m['variables']['dataType'] == 'SINGLE_SELECT' and [o['name'] for o in m['variables']['singleSelectOptions']] == ['Ready','In delivery','Blocked','Accepted','Cancelled'] for m in p['mutations'])" \
        "PB.5 State single-select field created with the five lineage options" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'createProjectV2Field' and m['variables']['name'] == 'Tranche' and m['variables']['dataType'] == 'NUMBER' for m in p['mutations']) and any(m['op'] == 'createProjectV2Field' and m['variables']['name'] == 'Owner' and m['variables']['dataType'] == 'TEXT' for m in p['mutations'])" \
        "PB.5 text and number fields created with their data types" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'addProjectV2ItemById' and m['variables']['content'] == {'kind': 'issue', 'number': 5001} and m['variables']['itemKey'] == '$WPS_DELIV' for m in p['mutations']) and any(m['op'] == 'addProjectV2ItemById' and m['variables']['content'] == {'kind': 'pull_request', 'number': 4002} for m in p['mutations'])" \
        "PB.5 anchor issue and delivery PR are added by content" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'addProjectV2DraftIssue' and m['variables']['itemKey'] == '$WPS_BARE' and 'wp:$WPS_BARE' in m['variables']['body'] and 'wp:' in m['variables']['title'] + m['variables']['body'] for m in p['mutations'])" \
        "PB.5 a work package with no GitHub object becomes a draft keyed by its WBS id" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'updateProjectV2ItemFieldValue' and m['variables']['field'] == 'Owner' and m['variables']['value'] == 'bob' and m['variables']['itemKey'] == '$WPS_DELIV' for m in p['mutations'])" \
        "PB.5 text field value mutation" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'updateProjectV2ItemFieldValue' and m['variables']['field'] == 'Tranche' and m['variables']['value'] == 2 for m in p['mutations'])" \
        "PB.5 number field value mutation" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'updateProjectV2ItemFieldValue' and m['variables']['field'] == 'State' and m['variables']['value'] == 'In delivery' for m in p['mutations'])" \
        "PB.5 single-select field value mutation" || pb5=0
      expect_field "$tmp/plan_create.json" \
        "any(m['op'] == 'updateProjectV2ItemFieldValue' and m['variables']['field'] == 'PR link' and m['variables']['value'] == 'https://github.com/nonagenticai/conveyor/pull/4001' for m in p['mutations'])" \
        "PB.5 PR link is a text field value" || pb5=0
    else
      bad "PB.5 create plan failed (rc=$RC)"; pb5=0
    fi
    # clear-project mutation shape from a stale non-null value
    python3 - "$tmp/board5.json" "$tmp/existing5.json" "$WPS_BARE" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
bundle = json.load(open(sys.argv[1]))
desired = PB.desired_board(bundle=bundle)
fields = {}
for idx, spec in enumerate(PB.FIELD_SPECS):
    fields[spec["name"]] = {
        "id": f"F{idx}", "data_type": spec["data_type"],
        "options": {o["name"]: f"O_{o['name']}" for o in spec.get("options") or []},
    }
items = []
for idx, item in enumerate(desired["items"]):
    vals = {k: v for k, v in item["fields"].items() if v is not None}
    items.append({
        "item_id": f"I{idx}",
        "content": {"content_type": "draft", "number": None, "title": item["draft_title"]},
        "fields": vals,
    })
for item in items:
    if item["fields"].get("Work package") == sys.argv[3]:
        item["fields"]["Owner"] = "ghost"
json.dump({"project": {"id": "PVT_x", "title": desired["name"], "public": False},
           "fields": fields, "items": items}, open(sys.argv[2], "w"), indent=1)
PY
    run_cli "$tmp/plan_clear.json" --sync-plan --board-file "$tmp/board5.json" \
      --existing "$tmp/existing5.json" --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_clear.json" \
        "len(p['mutations']) == 1 and p['mutations'][0]['op'] == 'clearProjectV2ItemFieldValue' and p['mutations'][0]['variables']['field'] == 'Owner' and p['mutations'][0]['variables']['itemKey'] == '$WPS_BARE'" \
        "PB.5 clear mutation for a null value" || pb5=0
    else
      bad "PB.5 clear plan failed (rc=$RC)"; pb5=0
    fi
  else
    bad "PB.5 board projection failed (rc=$RC)"; pb5=0
  fi
  [ "$pb5" -eq 1 ] && ok "PB.5 the sync emits create-field, add-item-by-id, add-draft-issue, update-field-value (text, number, single-select) and clear-field-value mutations with project, field and value variables"
fi

# ---------------------------------------------------------------- PB.6
if wants PB.6; then
  pb6=1
  env -u PROJECT_BOARD_TOKEN -u GH_TOKEN -u GITHUB_TOKEN \
    $M --sync --repo nonagenticai/conveyor --dry-run --plan "$A3" \
    >"$tmp/token.out" 2>"$tmp/token.err"
  RC=$?
  if [ "$RC" -eq 2 ] && grep -Fq "PROJECT_BOARD_TOKEN" "$tmp/token.err" \
    && grep -Fq "Projects: Read and write" "$tmp/token.err" \
    && grep -Fq "GITHUB_TOKEN cannot" "$tmp/token.err" \
    && grep -Fq "viewerCanCreateProjects" "$tmp/token.err" \
    && grep -Fq "Fallback" "$tmp/token.err" \
    && [ ! -s "$tmp/token.out" ]; then
    :
  else
    bad "PB.6 missing token gate failed (rc=$RC): $(head -c 400 "$tmp/token.err")"; pb6=0
  fi
  # viewerCanCreateProjects=false: the owner read succeeds (an App installation token reports
  # false), a plan that must CREATE a board raises the owner-permission refusal and creates
  # nothing, while a plan that updates an existing board is allowed.
  if python3 - "$tmp" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB

calls = []
def runner(args, stdin=None):
    calls.append(args)
    if args[:2] == ["api", "graphql"]:
        return json.dumps({"data": {"organization": {
            "id": "O_x", "login": "nonagenticai",
            "viewerCanCreateProjects": False,
            "projectsV2": {"pageInfo": {"hasNextPage": False, "endCursor": None},
                           "nodes": []},
        }}})
    raise AssertionError("unexpected non-graphql call")

client = PB.GitHubClient("nonagenticai/conveyor", "tok", runner=runner)
owner = PB._resolve_owner(client, "nonagenticai", "org")
assert owner["viewer_can_create_projects"] is False, owner
assert calls, "no call made"
# only the read-only owner query was issued; nothing creates a board
assert all("mutation" not in str(c) for c in calls)
# an existing board (project action update) is synced without the create check
PB._require_project_create(owner, {"project": {"action": "update"}}, "nonagenticai")
try:
    PB._require_project_create(owner, {"project": {"action": "create"}}, "nonagenticai")
except PermissionError as error:
    message = str(error)
    assert "nonagenticai" in message
    assert "Projects: Read and write" in message
    assert "viewerCanCreateProjects=false" in message
else:
    raise SystemExit("expected PermissionError")
PY
  then
    :
  else
    bad "PB.6 permission refusal gate failed"; pb6=0
  fi
  [ "$pb6" -eq 1 ] && ok "PB.6 a missing token or a create-required viewercancreateprojects=false fails closed with the exact secret and Projects permission the owner must grant, while an existing board is updated without the create check and nothing creates or mutates a board"
fi

# ---------------------------------------------------------------- PB.7
if wants PB.7; then
  pb7=1
  wf=".github/workflows/project-board.yml"
  if [ ! -f "$wf" ]; then
    bad "PB.7 workflow $wf missing"; pb7=0
  else
    for needle in "schedule:" "workflow_dispatch:" "pull_request:" "cron:" \
      "PROJECT_BOARD_TOKEN" "secrets.PROJECT_BOARD_TOKEN" "--sync" "--dry-run" \
      "install-design-pack-data.sh" "persist-credentials: false" \
      "bash scripts/ci/tests/project_board.sh" "Project board fixtures" \
      "github.event_name != 'pull_request'" \
      "actions/create-github-app-token" "secrets.CI_BOT_APP_ID" \
      "secrets.CI_BOT_APP_PRIVATE_KEY" "permission-organization-projects: write" \
      "permission-contents: read" "permission-issues: read" \
      "permission-pull-requests: read" "default: projects" \
      "MODE:-projects" \
      'steps.app-token.outputs.token || secrets.PROJECT_BOARD_TOKEN'; do
      if ! grep -Fq -- "$needle" "$wf"; then
        bad "PB.7 workflow lacks $needle"; pb7=0
      fi
    done
    if ! grep -Fq "Require a Projects-capable token" "$wf"; then
      bad "PB.7 workflow lacks the token gate step"; pb7=0
    fi
    app_line=$(grep -n "uses: actions/create-github-app-token" "$wf" | head -1 | cut -d: -f1)
    gate_line=$(grep -n "Require a Projects-capable token" "$wf" | head -1 | cut -d: -f1)
    sync_line=$(grep -n "name: Sync boards" "$wf" | head -1 | cut -d: -f1)
    if [ -z "$app_line" ] || [ -z "$gate_line" ] || [ -z "$sync_line" ] \
      || [ "$app_line" -ge "$gate_line" ] || [ "$gate_line" -ge "$sync_line" ]; then
      bad "PB.7 App token mint and token gate must precede the sync step"; pb7=0
    fi
    if grep -Eq 'default: *programme' "$wf"; then
      bad "PB.7 workflow_dispatch default mode must be projects, not programme (ADR-0043-1)"; pb7=0
    fi
    if grep -Eq 'permission-projects:' "$wf"; then
      bad "PB.7 workflow requests the invalid permission-projects input (use permission-organization-projects)"; pb7=0
    fi
    if grep -Fq 'MODE:-programme' "$wf"; then
      bad "PB.7 schedule mode fallback must be projects, not programme (ADR-0043-1)"; pb7=0
    fi
    if grep -Eq "public: *true|updateProjectV2|visibility" "$wf"; then
      bad "PB.7 workflow must not publish or directly mutate a board"; pb7=0
    fi
    if command -v actionlint >/dev/null 2>&1; then
      if actionlint "$wf" >"$tmp/actionlint.out" 2>&1; then
        :
      else
        bad "PB.7 actionlint failed: $(head -c 400 "$tmp/actionlint.out")"; pb7=0
      fi
    else
      echo "SKIP: actionlint absent (PB.7)"
    fi
  fi
  [ "$pb7" -eq 1 ] && ok "PB.7 the project-board workflow mints the ci-bot App token (organization_projects: write), prefers it over PROJECT_BOARD_TOKEN, gates on a Projects-capable token before the sync step, defaults schedule and dispatch to projects (ADR-0043-1), and publishes nothing"
fi

# ---------------------------------------------------------------- PB.8
if wants PB.8; then
  pb8=1
  run_cli "$tmp/a3.json" --plan "$A3" --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/a3.json" \
      "p['mode'] == 'projects' and p['counts']['projects'] == 85 and p['counts']['tranches'] == 14 and p['counts']['work_packages'] == 310" \
      "PB.8 committed A3 plan projects 85 projects, 14 tranches and 310 work packages" || pb8=0
    expect_field "$tmp/a3.json" \
      "len(p['boards']) == 85 and sum(len(b['items']) for b in p['boards']) == 310" \
      "PB.8 85 boards carry the 310 items" || pb8=0
    expect_field "$tmp/a3.json" \
      "p['counts']['states'] == {'Blocked': 238, 'Ready': 72} and 'In delivery' not in p['counts']['states'] and 'Accepted' not in p['counts']['states'] and 'Cancelled' not in p['counts']['states']" \
      "PB.8 states are the lineage derivation only (Ready, or Blocked by open needs prerequisites)" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(set(i['fields']) == set(p['fields']) for b in p['boards'] for i in b['items'])" \
      "PB.8 every item carries every board field" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(i['fields']['Owner'] is None and i['fields']['PR link'] is None and i['fields']['Delivery PR'] is None and i['fields']['Merge SHA'] is None for b in p['boards'] for i in b['items'])" \
      "PB.8 no invented owner, PR link or merge SHA without GitHub state" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(i['fields']['State'] in ('Ready', 'Blocked') for b in p['boards'] for i in b['items']) and all(i['fields']['Acceptance'] is not None for b in p['boards'] for i in b['items'])" \
      "PB.8 acceptance comes from the plan's scenario list for every work package" || pb8=0
    expect_field "$tmp/a3.json" \
      "any(b['project_key'] == 'A1' and len(b['items']) == 5 and b['tranche'] == 4 for b in p['boards'])" \
      "PB.8 the A1 project board carries its 5 work packages in tranche 4" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(b['name'].startswith(b['project_key'] + ' — ') and not b['name'].startswith(b['project_key'] + ' — ' + b['project_key']) for b in p['boards'])" \
      "PB.8 every board name starts with its project key and does not repeat the key" || pb8=0
  else
    bad "PB.8 A3 projection failed (rc=$RC): $(head -c 400 "$tmp/a3.json.err")"; pb8=0
  fi
  run_cli "$tmp/a3prog.json" --plan "$A3" --mode programme --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/a3prog.json" \
      "p['mode'] == 'programme' and len(p['groups']) == 85 and len(p['items']) == 310 and p['counts']['tranches'] == 14" \
      "PB.8 programme mode covers the same 85 groups and 310 items" || pb8=0
  else
    bad "PB.8 A3 programme mode failed (rc=$RC)"; pb8=0
  fi
  [ "$pb8" -eq 1 ] && ok "PB.8 the committed A3 plan projects 85 projects, 14 tranches and 310 work packages honestly (72 Ready, 238 Blocked by open needs prerequisites, no invented owner, PR link or merge SHA)"
fi

# ---------------------------------------------------------------- PB.9
if wants PB.9; then
  pb9=1
  doc="docs/plans/project-board-layout.md"
  if [ ! -f "$doc" ]; then
    bad "PB.9 $doc missing"; pb9=0
  else
    for needle in "one Projects v2 board per conveyor \`project\`" "conveyor programme" \
      "Ready" "In delivery" "Blocked" "Accepted" "Cancelled" "idempotent" \
      "PROJECT_BOARD_TOKEN" "Projects: Read and write" "GITHUB_TOKEN" "Fallback" \
      "viewerCanCreateProjects" "never invented" "PR link" "Owner" "Acceptance" \
      "Merge SHA" "Scenarios" "Tasks" "Draft" "private" "install-design-pack-data.sh" \
      "gitignored" "fixtures" \
      "actions/create-github-app-token" "CI_BOT_APP_ID" "CI_BOT_APP_PRIVATE_KEY" \
      "ci-bot App" "permission-organization-projects: write" "permission-contents: read" \
      "permission-issues: read" "permission-pull-requests: read" \
      'defaults to `projects`'; do
      if ! grep -Fq -- "$needle" "$doc"; then
        bad "PB.9 layout doc lacks $needle"; pb9=0
      fi
    done
    for field in Project Tranche "Work package" "Delivery PR" "PR link" State Owner Acceptance "Merge SHA" Scenarios Tasks; do
      if ! grep -Fq -- "\`$field\`" "$doc"; then
        bad "PB.9 layout doc lacks field $field"; pb9=0
      fi
    done
    mkdir -p "$tmp/empty-record"
    run_cli "$tmp/nomsp.json" --record "$tmp/empty-record" --plan "$A3" --json
    if [ "$RC" -eq 2 ] && grep -Fq "install-design-pack-data.sh" "$tmp/nomsp.json.err" \
      && grep -Fq "gitignored" "$tmp/nomsp.json.err" \
      && grep -Fq -- "--plan" "$tmp/nomsp.json.err"; then
      :
    else
      bad "PB.9 missing-snapshot message failed (rc=$RC): $(head -c 300 "$tmp/nomsp.json.err")"; pb9=0
    fi
  fi
  [ "$pb9" -eq 1 ] && ok "PB.9 docs/plans/project-board-layout.md documents the default one-board-per-project topology, the programme-board alternative, the fields, states, idempotent sync, private-board rule, the ci-bot App token route with the PROJECT_BOARD_TOKEN fallback, the projects workflow default and the human-maintained fallback"
fi

# ---------------------------------------------------------------- PB.10
if wants PB.10; then
  pb10=1
  mkdir -p "$tmp/fakebin"
  cat >"$tmp/fakebin/gh" <<'FAKE'
#!/usr/bin/env bash
# Fake gh for PB.10: fail the first N calls with the recorded HTTP/2 REFUSED_STREAM transport
# error, then succeed; validation mode always exits 1 with a non-transient 422.
count_file="${FAKE_GH_COUNT:?}"
n=$(cat "$count_file" 2>/dev/null || echo 0)
n=$((n + 1))
printf '%s\n' "$n" >"$count_file"
if [ "${FAKE_GH_MODE:-transient}" = "transient" ]; then
  if [ "$n" -le "${FAKE_GH_FAILURES:-2}" ]; then
    printf '%s\n' 'Post "https://api.github.com/graphql": http2: Transport: cannot retry err [stream error: stream ID 1; REFUSED_STREAM; received from peer] after Request.Body was written; define Request.GetBody to avoid this error' >&2
    exit 1
  fi
  printf '%s\n' '{"data":{"ok":true}}'
  exit 0
fi
printf '%s\n' 'HTTP 422: Validation Failed (https://api.github.com/graphql)' >&2
exit 1
FAKE
  chmod +x "$tmp/fakebin/gh"
  if PATH="$tmp/fakebin:$PATH" FAKE_GH_COUNT="$tmp/retry.count" FAKE_GH_MODE=transient FAKE_GH_FAILURES=2 python3 - <<'PY'
import os, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
PB.GH_RETRY_BASE_SECONDS = 0.01
out = PB.gh_runner("tok")(["api", "graphql", "--input", "-"], stdin='{"query":"query { viewer { login } }"}')
assert '"ok":true' in out.replace(" ", ""), out
assert open(os.environ["FAKE_GH_COUNT"]).read().strip() == "3", open(os.environ["FAKE_GH_COUNT"]).read()
PY
  then
    :
  else
    bad "PB.10 transient gh failure was not retried to success"; pb10=0
  fi
  if PATH="$tmp/fakebin:$PATH" FAKE_GH_COUNT="$tmp/notransient.count" FAKE_GH_MODE=validation python3 - <<'PY'
import os, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
PB.GH_RETRY_BASE_SECONDS = 0.01
try:
    PB.gh_runner("tok")(["api", "graphql", "--input", "-"], stdin='{"query":"query { viewer { login } }"}')
except PB.GitHubError as error:
    assert "Validation Failed" in str(error)
else:
    raise SystemExit("expected GitHubError")
assert open(os.environ["FAKE_GH_COUNT"]).read().strip() == "1", open(os.environ["FAKE_GH_COUNT"]).read()
PY
  then
    :
  else
    bad "PB.10 non-transient gh failure was retried or not raised"; pb10=0
  fi
  if python3 - <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
PB.GH_RETRY_BASE_SECONDS = 0.01
calls = []
def runner(args, stdin=None):
    calls.append(args)
    if len(calls) == 1:
        return json.dumps({"errors": [{"type": "RATE_LIMITED", "message": "API rate limit exceeded"}]})
    return json.dumps({"data": {"ok": True}})
client = PB.GitHubClient("o/r", "tok", runner=runner)
assert client.graphql("query { x }") == {"ok": True}
assert len(calls) == 2, len(calls)
PY
  then
    :
  else
    bad "PB.10 GraphQL RATE_LIMITED error was not retried"; pb10=0
  fi
  [ "$pb10" -eq 1 ] && ok "PB.10 gh_runner retries a transient transport failure (HTTP/2 REFUSED_STREAM) and raises a non-transient failure at once"
fi

# ---------------------------------------------------------------- PB.11
if wants PB.11; then
  pb11=1
  run_cli "$tmp/board11.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    # Synthesise an interrupted sync: every item exists, but the draft items were created
    # without any field value (the update phase never reached them).
    python3 - "$tmp/board11.json" "$tmp/existing11.json" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
bundle = json.load(open(sys.argv[1]))
desired = PB.desired_board(bundle=bundle)
fields = {}
for idx, spec in enumerate(PB.FIELD_SPECS):
    options = {o["name"]: f"OPT_{spec['name']}_{o['name']}" for o in spec.get("options") or []}
    fields[spec["name"]] = {"id": f"F{idx}", "data_type": spec["data_type"], "options": options}
items = []
for idx, item in enumerate(desired["items"]):
    content = item.get("content")
    if content:
        ctype = content["kind"]
        existing_content = {"content_type": ctype, "number": content["number"],
                            "title": item["title"]}
    else:
        ctype = "draft"
        existing_content = {"content_type": "draft", "number": None,
                            "title": item["draft_title"]}
    items.append({
        "item_id": f"I{idx}",
        "content": existing_content,
        "fields": {} if ctype == "draft" else {k: v for k, v in item["fields"].items() if v is not None},
    })
json.dump({
    "project": {"id": "PVT_x", "title": desired["name"], "number": 1, "public": False},
    "fields": fields,
    "items": items,
}, open(sys.argv[2], "w"), indent=1)
PY
    run_cli "$tmp/plan_resume.json" --sync-plan --board-file "$tmp/board11.json" \
      --existing "$tmp/existing11.json" --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_resume.json" \
        "p['changes']['create_drafts'] == [] and p['changes']['create_items'] == [] and p['changes']['extras'] == [] and len(p['matched_items']) == 7 and len(p['changes']['update_values']) == 34" \
        "PB.11 interrupted draft items are resumed by title with no duplicate draft" || pb11=0
    else
      bad "PB.11 resume plan failed (rc=$RC)"; pb11=0
    fi
  else
    bad "PB.11 board projection failed (rc=$RC)"; pb11=0
  fi
  [ "$pb11" -eq 1 ] && ok "PB.11 a draft item created before an interrupted sync is resumed by title, not duplicated"
fi

# ---------------------------------------------------------------- PB.10
if wants PB.10; then
  pb10=1
  mkdir -p "$tmp/fakebin"
  cat >"$tmp/fakebin/gh" <<'FAKE'
#!/usr/bin/env bash
# Fake gh for PB.10: fail the first N calls with the recorded HTTP/2 REFUSED_STREAM transport
# error, then succeed; validation mode always exits 1 with a non-transient 422.
count_file="${FAKE_GH_COUNT:?}"
n=$(cat "$count_file" 2>/dev/null || echo 0)
n=$((n + 1))
printf '%s\n' "$n" >"$count_file"
if [ "${FAKE_GH_MODE:-transient}" = "transient" ]; then
  if [ "$n" -le "${FAKE_GH_FAILURES:-2}" ]; then
    printf '%s\n' 'Post "https://api.github.com/graphql": http2: Transport: cannot retry err [stream error: stream ID 1; REFUSED_STREAM; received from peer] after Request.Body was written; define Request.GetBody to avoid this error' >&2
    exit 1
  fi
  printf '%s\n' '{"data":{"ok":true}}'
  exit 0
fi
printf '%s\n' 'HTTP 422: Validation Failed (https://api.github.com/graphql)' >&2
exit 1
FAKE
  chmod +x "$tmp/fakebin/gh"
  if PATH="$tmp/fakebin:$PATH" FAKE_GH_COUNT="$tmp/retry.count" FAKE_GH_MODE=transient FAKE_GH_FAILURES=2 python3 - <<'PY'
import os, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
PB.GH_RETRY_BASE_SECONDS = 0.01
out = PB.gh_runner("tok")(["api", "graphql", "--input", "-"], stdin='{"query":"query { viewer { login } }"}')
assert '"ok":true' in out.replace(" ", ""), out
assert open(os.environ["FAKE_GH_COUNT"]).read().strip() == "3", open(os.environ["FAKE_GH_COUNT"]).read()
PY
  then
    :
  else
    bad "PB.10 transient gh failure was not retried to success"; pb10=0
  fi
  if PATH="$tmp/fakebin:$PATH" FAKE_GH_COUNT="$tmp/notransient.count" FAKE_GH_MODE=validation python3 - <<'PY'
import os, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
PB.GH_RETRY_BASE_SECONDS = 0.01
try:
    PB.gh_runner("tok")(["api", "graphql", "--input", "-"], stdin='{"query":"query { viewer { login } }"}')
except PB.GitHubError as error:
    assert "Validation Failed" in str(error)
else:
    raise SystemExit("expected GitHubError")
assert open(os.environ["FAKE_GH_COUNT"]).read().strip() == "1", open(os.environ["FAKE_GH_COUNT"]).read()
PY
  then
    :
  else
    bad "PB.10 non-transient gh failure was retried or not raised"; pb10=0
  fi
  if python3 - <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
PB.GH_RETRY_BASE_SECONDS = 0.01
calls = []
def runner(args, stdin=None):
    calls.append(args)
    if len(calls) == 1:
        return json.dumps({"errors": [{"type": "RATE_LIMITED", "message": "API rate limit exceeded"}]})
    return json.dumps({"data": {"ok": True}})
client = PB.GitHubClient("o/r", "tok", runner=runner)
assert client.graphql("query { x }") == {"ok": True}
assert len(calls) == 2, len(calls)
PY
  then
    :
  else
    bad "PB.10 GraphQL RATE_LIMITED error was not retried"; pb10=0
  fi
  [ "$pb10" -eq 1 ] && ok "PB.10 gh_runner retries a transient transport failure (HTTP/2 REFUSED_STREAM) and raises a non-transient failure at once"
fi

# ---------------------------------------------------------------- PB.11
if wants PB.11; then
  pb11=1
  run_cli "$tmp/board11.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    # Synthesise an interrupted sync: every item exists, but the draft items were created
    # without any field value (the update phase never reached them).
    python3 - "$tmp/board11.json" "$tmp/existing11.json" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
bundle = json.load(open(sys.argv[1]))
desired = PB.desired_board(bundle=bundle)
fields = {}
for idx, spec in enumerate(PB.FIELD_SPECS):
    options = {o["name"]: f"OPT_{spec['name']}_{o['name']}" for o in spec.get("options") or []}
    fields[spec["name"]] = {"id": f"F{idx}", "data_type": spec["data_type"], "options": options}
items = []
for idx, item in enumerate(desired["items"]):
    content = item.get("content")
    if content:
        ctype = content["kind"]
        existing_content = {"content_type": ctype, "number": content["number"],
                            "title": item["title"]}
    else:
        ctype = "draft"
        existing_content = {"content_type": "draft", "number": None,
                            "title": item["draft_title"]}
    items.append({
        "item_id": f"I{idx}",
        "content": existing_content,
        "fields": {} if ctype == "draft" else {k: v for k, v in item["fields"].items() if v is not None},
    })
json.dump({
    "project": {"id": "PVT_x", "title": desired["name"], "number": 1, "public": False},
    "fields": fields,
    "items": items,
}, open(sys.argv[2], "w"), indent=1)
PY
    run_cli "$tmp/plan_resume.json" --sync-plan --board-file "$tmp/board11.json" \
      --existing "$tmp/existing11.json" --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_resume.json" \
        "p['changes']['create_drafts'] == [] and p['changes']['create_items'] == [] and p['changes']['extras'] == [] and len(p['matched_items']) == 7 and len(p['changes']['update_values']) == 34" \
        "PB.11 interrupted draft items are resumed by title with no duplicate draft" || pb11=0
    else
      bad "PB.11 resume plan failed (rc=$RC)"; pb11=0
    fi
  else
    bad "PB.11 board projection failed (rc=$RC)"; pb11=0
  fi
  [ "$pb11" -eq 1 ] && ok "PB.11 a draft item created before an interrupted sync is resumed by title, not duplicated"
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
