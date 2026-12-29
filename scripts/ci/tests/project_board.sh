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
# @verify=PB.8 the committed A3 plan projects 86 projects, 14 tranches and 321 work packages honestly
# @verify=PB.9 the board layout document names the layout, fields, states, Status, token grants and the projects workflow default
# @verify=PB.10 gh_runner retries a transient transport failure and raises a non-transient failure at once
# @verify=PB.11 a draft item created before an interrupted sync is resumed by title, not duplicated
# @verify=PB.12 the native Status lane is derived from the lineage State and the merged fact
# @verify=PB.13 the board resolves a PR work package from its branch wp8 and its closing anchor issue
# @verify=PB.14 the sync ensures the five Status options and re-applies item Status after an option update
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "project_board.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|PB.1|PB.2|PB.3|PB.4|PB.5|PB.6|PB.7|PB.8|PB.9|PB.10|PB.11|PB.12|PB.13|PB.14) ;;
  *) echo "project_board.sh: unknown scenario $only (want PB.1..PB.14)" >&2; exit 2 ;;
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
WPS_BRANCH="99999999-9999-4999-8999-999999999999"
WPS_ANCHOR="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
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
      "p['boards'][0]['name'] == 'T1 — Fixture programme project' and p['boards'][0]['tranche'] == 2 and len(p['boards'][0]['items']) == 9" \
      "PB.1 one board for the project and its 9 work packages" || pb1=0
    expect_field "$tmp/t1.json" \
      "p['fields'] == ['Project','Tranche','Work package','Delivery PR','PR link','State','Status','Owner','Acceptance','Merge SHA','Scenarios','Tasks']" \
      "PB.1 board fields include PR link, State, Status, Owner and Acceptance" || pb1=0
    expect_field "$tmp/t1.json" \
      "all(i['id'] != '$WPS_OTHER' for i in p['boards'][0]['items'])" \
      "PB.1 another project's items are excluded" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_OK' and i['fields']['State'] == 'Ready' and i['fields']['Status'] == 'Ready' and i['fields']['Owner'] == 'alice' and i['owner_source'] == 'wbs_node.owner' and i['fields']['Project'] == 'T1' and i['fields']['Tranche'] == 2 and i['fields']['PR link'] is None and i['fields']['Delivery PR'] is None and i['fields']['Merge SHA'] is None and 'the smoke scenario passes' in i['fields']['Acceptance'] and '0/1 scenarios' in i['fields']['Acceptance'] and i['fields']['Tasks'] == 0 for i in p['boards'][0]['items'])" \
      "PB.1 Ready work package with record owner and acceptance" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_DELIV' and i['fields']['State'] == 'In delivery' and i['fields']['Status'] == 'In Progress' and i['fields']['Owner'] == 'bob' and i['owner_source'] == 'delivery_pr.author' and i['fields']['Delivery PR'] == 4001 and i['fields']['PR link'] == 'https://github.com/nonagenticai/conveyor/pull/4001' and i['fields']['Tasks'] == 1 and i['fields']['Scenarios'] == '1/1' and i['anchor_issue'] == 5001 and i['tasks'][0]['number'] == 5002 and i['tasks'][0]['parent'] == 5001 for i in p['boards'][0]['items'])" \
      "PB.1 In delivery work package with PR link, author owner, anchor and task" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_MERGED' and i['fields']['State'] == 'Blocked' and i['fields']['Status'] == 'QA' and i['fields']['Merge SHA'] == 'abc1234' and i['fields']['Owner'] == 'carol' and i['fields']['Delivery PR'] == 4002 for i in p['boards'][0]['items'])" \
      "PB.1 merged-awaiting-acceptance is Blocked/QA with merge SHA" || pb1=0
    expect_field "$tmp/t1.json" \
      "any(i['id'] == '$WPS_NEEDS' and i['fields']['State'] == 'Blocked' and i['fields']['Status'] == 'Todo' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_ACCEPTED' and i['fields']['State'] == 'Accepted' and i['fields']['Status'] == 'Done' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_CANCELLED' and i['fields']['State'] == 'Cancelled' and i['fields']['Status'] == 'Todo' for i in p['boards'][0]['items'])" \
      "PB.1 all five lineage states pass through with their Status lane" || pb1=0
    expect_field "$tmp/t1.json" \
      "p['boards'][0]['counts']['states'] == {'Accepted': 1, 'Blocked': 2, 'Cancelled': 1, 'In delivery': 3, 'Ready': 2} and p['boards'][0]['counts']['statuses'] == {'Done': 1, 'In Progress': 3, 'QA': 1, 'Ready': 2, 'Todo': 2}" \
      "PB.1 board state and status counts" || pb1=0
  else
    bad "PB.1 T1 projection failed (rc=$RC): $(head -c 400 "$tmp/t1.json.err")"; pb1=0
  fi
  run_cli "$tmp/t0.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T0 --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/t0.json" \
      "len(p['boards']) == 1 and len(p['boards'][0]['items']) == 1 and p['boards'][0]['items'][0]['id'] == '$WPS_OTHER' and p['boards'][0]['items'][0]['fields']['Project'] == 'T0' and p['boards'][0]['items'][0]['anchor_issue'] == 5017 and p['boards'][0]['items'][0]['fields']['State'] == 'Ready' and p['boards'][0]['items'][0]['fields']['Status'] == 'Ready'" \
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
      "p['mode'] == 'programme' and p['name'] == 'conveyor programme' and len(p['groups']) == 2 and len(p['items']) == 10" \
      "PB.2 programme board grouping" || pb2=0
    expect_field "$tmp/prog.json" \
      "[g['project_key'] for g in p['groups']] == ['T0', 'T1'] and p['groups'][0]['tranche'] == 0 and p['groups'][1]['tranche'] == 2 and p['groups'][1]['work_packages'] == 9" \
      "PB.2 project groups carry tranche and work-package counts" || pb2=0
    expect_field "$tmp/prog.json" \
      "all(i['fields']['Project'] in ('T0', 'T1') for i in p['items']) and any(i['fields']['Project'] == 'T1' and i['id'] == '$WPS_DELIV' and i['fields']['State'] == 'In delivery' and i['fields']['Status'] == 'In Progress' for i in p['items'])" \
      "PB.2 every item carries its Project field" || pb2=0
    expect_field "$tmp/prog.json" \
      "p['counts']['projects'] == 2 and p['counts']['tranches'] == 2 and p['counts']['work_packages'] == 10 and p['counts']['statuses'] == {'Done': 1, 'In Progress': 3, 'QA': 1, 'Ready': 3, 'Todo': 2}" \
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
    run_cli "$tmp/scenarios.json" --record "$FIX/record_scenarios.json" \
      --prs "$FIX/prs_scenarios.json" --repo nonagenticai/conveyor --project T1 --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/scenarios.json" \
        "any(i['id'] == 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb' and i['scenarios']['total'] == 2 and i['scenarios']['evidenced'] == 2 and i['scenarios']['ids'] == ['S1', 'S2'] and i['fields']['Scenarios'] == '2/2' and i['fields']['Acceptance'].startswith('2/2 scenarios') and i['acceptance']['scenarios_evidenced'] == 2 and i['acceptance']['scenarios_total'] == 2 and i['acceptance']['scenario_ids'] == ['S1', 'S2'] for i in p['boards'][0]['items'])" \
        "PB.3 a declared node scenario list fixes the total and the evidence count (node S1,S2; PR S1,S2,S3 -> 2/2)" || pb3=0
      expect_field "$tmp/scenarios.json" \
        "any(i['id'] == 'cccccccc-cccc-4ccc-8ccc-cccccccccccc' and i['scenarios']['total'] == 3 and i['scenarios']['evidenced'] == 3 and i['scenarios']['ids'] == ['U1', 'U2', 'U3'] and i['fields']['Scenarios'] == '3/3' and i['fields']['Acceptance'] == '3/3 scenarios' and i['acceptance']['scenarios_evidenced'] == 3 and i['acceptance']['scenarios_total'] == 3 for i in p['boards'][0]['items'])" \
        "PB.3 a node with no declared scenarios still counts the PR's own 3/3" || pb3=0
    else
      bad "PB.3 scenario-count projection failed (rc=$RC): $(head -c 400 "$tmp/scenarios.json.err")"; pb3=0
    fi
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
        "len(p['changes']['create_fields']) == 12 and len(p['changes']['create_items']) == 4 and len(p['changes']['create_drafts']) == 5" \
        "PB.4 missing fields, content items and drafts are planned" || pb4=0
      expect_field "$tmp/plan_empty.json" \
        "sorted((i['content']['kind'], i['content']['number']) for i in p['changes']['create_items']) == [('issue', 5001), ('issue', 5003), ('pull_request', 4002), ('pull_request', 4003)]" \
        "PB.4 anchor issues and delivery PRs become content items" || pb4=0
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
    fields[spec["name"]] = {
        "id": f"F{idx}", "data_type": spec["data_type"], "options": options,
        "option_specs": [
            {"id": options[o["name"]], "name": o["name"], "color": o.get("color"),
             "description": o.get("description")}
            for o in spec.get("options") or []
        ],
    }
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
        "p['changed'] is False and p['mutations'] == [] and p['changes']['unchanged_items'] == 9 and p['changes']['extras'] == []" \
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
    "fields": {"Work package": "ffffffff-ffff-4fff-8fff-ffffffffffff"},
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
    python3 - "$tmp/existing.json" "$tmp/existing_public.json" "$tmp/existing_noopt.json" "$tmp/existing_status_default.json" <<'PY'
import json, sys
ex = json.load(open(sys.argv[1]))
pub = json.loads(json.dumps(ex))
pub["project"]["public"] = True
json.dump(pub, open(sys.argv[2], "w"), indent=1)
noopt = json.loads(json.dumps(ex))
noopt["fields"]["State"]["options"].pop("Cancelled")
noopt["fields"]["State"]["option_specs"] = [
    o for o in noopt["fields"]["State"]["option_specs"] if o["name"] != "Cancelled"
]
json.dump(noopt, open(sys.argv[3], "w"), indent=1)
default = json.loads(json.dumps(ex))
default["fields"]["Status"] = {
    "id": default["fields"]["Status"]["id"], "data_type": "SINGLE_SELECT",
    "options": {"Todo": "OPT_Todo", "In Progress": "OPT_In Progress", "Done": "OPT_Done"},
    "option_specs": [
        {"id": "OPT_Todo", "name": "Todo", "color": "GRAY",
         "description": "This item hasn't been started"},
        {"id": "OPT_In Progress", "name": "In Progress", "color": "YELLOW",
         "description": "This item is being actively worked on"},
        {"id": "OPT_Done", "name": "Done", "color": "GREEN",
         "description": "This item is completed"},
    ],
}
default["items"].append({
    "item_id": "I_EXTRA_STATUS",
    "content": {"content_type": "draft", "number": None, "title": "extra with status"},
    "fields": {"Work package": "ffffffff-ffff-4fff-8fff-ffffffffffff", "Status": "In Progress"},
})
json.dump(default, open(sys.argv[4], "w"), indent=1)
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
    run_cli "$tmp/plan_status_default.json" --sync-plan --board-file "$tmp/board1.json" \
      --existing "$tmp/existing_status_default.json" --project-id PVT_x --json
    if [ "$RC" -eq 0 ]; then
      expect_field "$tmp/plan_status_default.json" \
        "p['changed'] is True and len(p['changes']['update_fields']) == 1 and p['changes']['update_fields'][0]['field'] == 'Status' and [o['name'] for o in p['changes']['update_fields'][0]['options']] == ['Todo','Ready','In Progress','QA','Done']" \
        "PB.4 incomplete Status field is reconciled via update_fields, not refused" || pb4=0
      expect_field "$tmp/plan_status_default.json" \
        "p['mutations'][0]['op'] == 'updateProjectV2Field' and p['mutations'][0]['variables']['name'] == 'Status' and [o['name'] for o in p['mutations'][0]['variables']['singleSelectOptions']] == ['Todo','Ready','In Progress','QA','Done']" \
        "PB.4 updateProjectV2Field precedes the item value writes" || pb4=0
      expect_field "$tmp/plan_status_default.json" \
        "sum(1 for u in p['changes']['update_values'] if u['field'] == 'Status') == 10 and any(u['item_id'] == 'I_EXTRA_STATUS' and u['field'] == 'Status' and u['to'] == 'In Progress' for u in p['changes']['update_values'])" \
        "PB.4 every desired item Status is re-applied and an extra's Status is restored after the option update" || pb4=0
    else
      bad "PB.4 Status option reconciliation failed (rc=$RC): $(head -c 400 "$tmp/plan_status_default.json.err")"; pb4=0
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
    opts = {o["name"]: f"O_{o['name']}" for o in spec.get("options") or []}
    fields[spec["name"]] = {
        "id": f"F{idx}", "data_type": spec["data_type"], "options": opts,
        "option_specs": [
            {"id": opts[o["name"]], "name": o["name"], "color": o.get("color"),
             "description": o.get("description")}
            for o in spec.get("options") or []
        ],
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
      "p['mode'] == 'projects' and p['counts']['projects'] == 86 and p['counts']['tranches'] == 14 and p['counts']['work_packages'] == 321" \
      "PB.8 committed A3 plan projects 86 projects, 14 tranches and 321 work packages" || pb8=0
    expect_field "$tmp/a3.json" \
      "len(p['boards']) == 86 and sum(len(b['items']) for b in p['boards']) == 321" \
      "PB.8 86 boards carry the 321 items" || pb8=0
    expect_field "$tmp/a3.json" \
      "p['counts']['states'] == {'Accepted': 69, 'Blocked': 209, 'Ready': 43} and 'In delivery' not in p['counts']['states'] and 'Cancelled' not in p['counts']['states']" \
      "PB.8 states are the lineage derivation only (Accepted for the eight accepted DESIGN-PUBLISH, P0 and SPEC-V2 work packages, the fifteen ARCH-* work packages, the eleven BLOG-PROGRAMME, CONTENT and T0 work packages, the two BLOG-B-023 work packages and the thirty-three Batch A work packages of CODING-DRILL, GEMBA-WALK, M0, PLATFORM, REMED, S00, S01 and WEBSITE-PROSPECTS, Ready, or Blocked by open needs prerequisites)" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(set(i['fields']) == set(p['fields']) for b in p['boards'] for i in b['items'])" \
      "PB.8 every item carries every board field" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(i['fields']['Owner'] is None and i['fields']['PR link'] is None and i['fields']['Delivery PR'] is None and i['fields']['Merge SHA'] is None for b in p['boards'] for i in b['items'])" \
      "PB.8 no invented owner, PR link or merge SHA without GitHub state" || pb8=0
    expect_field "$tmp/a3.json" \
      "all(i['fields']['State'] in ('Ready', 'Blocked', 'Accepted') for b in p['boards'] for i in b['items']) and all(i['fields']['Acceptance'] is not None for b in p['boards'] for i in b['items'])" \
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
      "p['mode'] == 'programme' and len(p['groups']) == 86 and len(p['items']) == 321 and p['counts']['tranches'] == 14" \
      "PB.8 programme mode covers the same 86 groups and 321 items" || pb8=0
  else
    bad "PB.8 A3 programme mode failed (rc=$RC)"; pb8=0
  fi
  [ "$pb8" -eq 1 ] && ok "PB.8 the committed A3 plan projects 86 projects, 14 tranches and 321 work packages honestly (69 Accepted for the delivered DESIGN-PUBLISH, P0, SPEC-V2, ARCH-*, BLOG-PROGRAMME, CONTENT, T0, BLOG-B-023 and Batch A work packages, 43 Ready, 209 Blocked by open needs prerequisites, no invented owner, PR link or merge SHA)"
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
      "gitignored" "fixtures" "Status" "Todo" "In Progress" "QA" "Done" \
      "updateProjectV2Field" "re-applies" \
      "actions/create-github-app-token" "CI_BOT_APP_ID" "CI_BOT_APP_PRIVATE_KEY" \
      "ci-bot App" "permission-organization-projects: write" "permission-contents: read" \
      "permission-issues: read" "permission-pull-requests: read" \
      'defaults to `projects`'; do
      if ! grep -Fq -- "$needle" "$doc"; then
        bad "PB.9 layout doc lacks $needle"; pb9=0
      fi
    done
    for field in Project Tranche "Work package" "Delivery PR" "PR link" State Status Owner Acceptance "Merge SHA" Scenarios Tasks; do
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
  [ "$pb9" -eq 1 ] && ok "PB.9 docs/plans/project-board-layout.md documents the default one-board-per-project topology, the programme-board alternative, the fields, states, Status mapping, idempotent sync, private-board rule, the ci-bot App token route with the PROJECT_BOARD_TOKEN fallback, the projects workflow default and the human-maintained fallback"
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
        "p['changes']['create_drafts'] == [] and p['changes']['create_items'] == [] and p['changes']['extras'] == [] and len(p['matched_items']) == 9 and len(p['changes']['update_values']) == 39" \
        "PB.11 interrupted draft items are resumed by title with no duplicate draft" || pb11=0
    else
      bad "PB.11 resume plan failed (rc=$RC)"; pb11=0
    fi
  else
    bad "PB.11 board projection failed (rc=$RC)"; pb11=0
  fi
  [ "$pb11" -eq 1 ] && ok "PB.11 a draft item created before an interrupted sync is resumed by title, not duplicated"
fi

# ---------------------------------------------------------------- PB.12
if wants PB.12; then
  pb12=1
  run_cli "$tmp/status.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/status.json" \
      "any(i['id'] == '$WPS_OK' and i['fields']['State'] == 'Ready' and i['fields']['Status'] == 'Ready' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_DELIV' and i['fields']['State'] == 'In delivery' and i['fields']['Status'] == 'In Progress' for i in p['boards'][0]['items'])" \
      "PB.12 Ready and In delivery map to Ready and In Progress" || pb12=0
    expect_field "$tmp/status.json" \
      "any(i['id'] == '$WPS_MERGED' and i['fields']['State'] == 'Blocked' and i['fields']['Status'] == 'QA' for i in p['boards'][0]['items'])" \
      "PB.12 merged-awaiting-acceptance maps to QA while State stays Blocked" || pb12=0
    expect_field "$tmp/status.json" \
      "any(i['id'] == '$WPS_NEEDS' and i['fields']['State'] == 'Blocked' and i['fields']['Status'] == 'Todo' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_ACCEPTED' and i['fields']['State'] == 'Accepted' and i['fields']['Status'] == 'Done' for i in p['boards'][0]['items']) and any(i['id'] == '$WPS_CANCELLED' and i['fields']['State'] == 'Cancelled' and i['fields']['Status'] == 'Todo' for i in p['boards'][0]['items'])" \
      "PB.12 blocked-prerequisite and cancelled are Todo and Accepted is Done" || pb12=0
    expect_field "$tmp/status.json" \
      "p['boards'][0]['counts']['statuses'] == {'Done': 1, 'In Progress': 3, 'QA': 1, 'Ready': 2, 'Todo': 2} and p['boards'][0]['counts']['states'] == {'Accepted': 1, 'Blocked': 2, 'Cancelled': 1, 'In delivery': 3, 'Ready': 2}" \
      "PB.12 Status is derived from State with no second source" || pb12=0
  else
    bad "PB.12 projection failed (rc=$RC): $(head -c 400 "$tmp/status.json.err")"; pb12=0
  fi
  [ "$pb12" -eq 1 ] && ok "PB.12 every lineage State maps to one native Status value: Ready->Ready, In delivery->In Progress, merged-awaiting-acceptance->QA, Accepted->Done, blocked-prerequisite and cancelled->Todo"
fi

# ---------------------------------------------------------------- PB.13
if wants PB.13; then
  pb13=1
  run_cli "$tmp/link.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/link.json" \
      "any(i['id'] == '$WPS_BRANCH' and i['fields']['State'] == 'In delivery' and i['fields']['Status'] == 'In Progress' and i['fields']['Delivery PR'] == 4003 for i in p['boards'][0]['items'])" \
      "PB.13 branch wp8 resolves a PR with no wp: label or Programme row" || pb13=0
    expect_field "$tmp/link.json" \
      "any(i['id'] == '$WPS_ANCHOR' and i['fields']['State'] == 'In delivery' and i['fields']['Status'] == 'In Progress' and i['fields']['Delivery PR'] == 4004 and i['anchor_issue'] == 5003 for i in p['boards'][0]['items'])" \
      "PB.13 closing anchor issue carrying wp:<uuid> resolves the PR" || pb13=0
    expect_field "$tmp/link.json" \
      "any(i['id'] == '$WPS_DELIV' and i['fields']['Delivery PR'] == 4001 and i['fields']['State'] == 'In delivery' for i in p['boards'][0]['items'])" \
      "PB.13 existing label/Programme-row resolution is unchanged" || pb13=0
  else
    bad "PB.13 projection failed (rc=$RC): $(head -c 400 "$tmp/link.json.err")"; pb13=0
  fi
  if python3 - "$FIX/prs.json" "$FIX/issues.json" <<'PY'
import json, sys
prs = {p["number"]: p for p in json.load(open(sys.argv[1]))}
issues = {i["number"]: i for i in json.load(open(sys.argv[2]))}
for number in (4003, 4004):
    pr = prs[number]
    assert not any(l.startswith("wp:") for l in pr.get("labels") or []), f"PR {number} carries a wp: label"
    assert "| work package" not in (pr.get("body") or "").lower(), f"PR {number} carries a Programme Work package row"
assert "Closes #5003" in prs[4004]["body"]
assert "wp:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa" in issues[5003]["labels"]
PY
  then
    :
  else
    bad "PB.13 linkage fixtures do not prove the label/Programme-free paths"; pb13=0
  fi
  [ "$pb13" -eq 1 ] && ok "PB.13 the board resolves a PR work package from its wp/<key>-<wp8>-<slug> branch and from a closing anchor issue carrying wp:<uuid>, without inventing labels or Programme rows"
fi

# ---------------------------------------------------------------- PB.14
if wants PB.14; then
  pb14=1
  if python3 - <<'PY'
import sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
assert PB.STATUS_OPTIONS == (
    ("Todo", "GREEN", "This item hasn't been started"),
    ("Ready", "GRAY", "These items have fully met their DoR"),
    ("In Progress", "YELLOW", "This is actively being worked on"),
    ("QA", "GRAY", "These items are ready for QA"),
    ("Done", "PURPLE", "This has been completed"),
), PB.STATUS_OPTIONS
spec = next(s for s in PB.FIELD_SPECS if s["name"] == "Status")
assert spec["data_type"] == "SINGLE_SELECT"
assert [(o["name"], o["color"], o["description"]) for o in spec["options"]] == list(PB.STATUS_OPTIONS)
PY
  then
    :
  else
    bad "PB.14 STATUS_OPTIONS do not match the owner's five options"; pb14=0
  fi
  run_cli "$tmp/board14.json" --record "$FIX/record.json" --plan "$FIX/plan.json" \
    --issues "$FIX/issues.json" --prs "$FIX/prs.json" --repo nonagenticai/conveyor \
    --project T1 --json
  if [ "$RC" -eq 0 ]; then
    if python3 - "$tmp/board14.json" "$tmp/existing14.json" "$tmp/plan14.json" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import project_board as PB
bundle = json.load(open(sys.argv[1]))
desired = PB.desired_board(bundle=bundle)
fields = {}
for idx, spec in enumerate(PB.FIELD_SPECS):
    opts = {o["name"]: f"OPT_{spec['name']}_{o['name']}" for o in spec.get("options") or []}
    fields[spec["name"]] = {
        "id": f"F{idx}", "data_type": spec["data_type"], "options": opts,
        "option_specs": [
            {"id": opts[o["name"]], "name": o["name"], "color": o.get("color"),
             "description": o.get("description")}
            for o in spec.get("options") or []
        ],
    }
items = []
for idx, item in enumerate(desired["items"]):
    items.append({
        "item_id": f"I{idx}",
        "content": {"content_type": "draft", "number": None, "title": item["draft_title"]},
        "fields": {k: v for k, v in item["fields"].items() if v is not None},
    })
# Board 82-style default Status: Todo/In Progress/Done only, values already set.
fields["Status"] = {
    "id": "F6", "data_type": "SINGLE_SELECT",
    "options": {"Todo": "OPT_Todo", "In Progress": "OPT_In Progress", "Done": "OPT_Done"},
    "option_specs": [
        {"id": "OPT_Todo", "name": "Todo", "color": "GRAY",
         "description": "This item hasn't been started"},
        {"id": "OPT_In Progress", "name": "In Progress", "color": "YELLOW",
         "description": "This item is being actively worked on"},
        {"id": "OPT_Done", "name": "Done", "color": "GREEN",
         "description": "This item is completed"},
    ],
}
items.append({
    "item_id": "I_EXTRA_STATUS",
    "content": {"content_type": "draft", "number": None, "title": "extra with status"},
    "fields": {"Work package": "ffffffff-ffff-4fff-8fff-ffffffffffff", "Status": "Done"},
})
existing = {
    "project": {"id": "PVT_x", "title": desired["name"], "number": 1, "public": False},
    "fields": fields,
    "items": items,
}
json.dump(existing, open(sys.argv[2], "w"), indent=1)
plan = PB.build_sync_plan(desired, existing=existing, project_id="PVT_x", owner="nonagenticai")
json.dump(plan, open(sys.argv[3], "w"), indent=1)
assert not plan["errors"], plan["errors"]
assert [u["field"] for u in plan["changes"]["update_fields"]] == ["Status"]
opts = plan["changes"]["update_fields"][0]["options"]
assert [(o["name"], o["color"], o["description"]) for o in opts] == list(PB.STATUS_OPTIONS)
assert plan["mutations"][0]["op"] == "updateProjectV2Field"
assert plan["mutations"][0]["variables"]["fieldId"] == "F6"
status_updates = [m for m in plan["mutations"] if m["op"] == "updateProjectV2ItemFieldValue"
                  and m["variables"]["field"] == "Status"]
assert len(status_updates) == 10, len(status_updates)
assert any(m["variables"]["itemId"] == "I_EXTRA_STATUS" and m["variables"]["value"] == "Done"
           for m in status_updates)
# execute_sync: the option update goes first, then Status values with the new option ids.
class FakeClient:
    def __init__(self):
        self.calls = []
    def graphql(self, query, variables=None):
        self.calls.append((query, variables or {}))
        if "updateProjectV2Field" in query:
            return {"updateProjectV2Field": {"projectV2Field": {
                "id": "F6", "name": "Status", "dataType": "SINGLE_SELECT",
                "options": [
                    {"id": "NEW_" + name.replace(" ", "_"), "name": name,
                     "color": color, "description": description}
                    for name, color, description in PB.STATUS_OPTIONS
                ],
            }}}
        return {"updateProjectV2ItemFieldValue": {"projectV2Item": {"id": "I"}}}
client = FakeClient()
PB.execute_sync(client, plan, owner_id="O_x", existing=existing)
assert "updateProjectV2Field" in client.calls[0][0]
assert [(o["name"], o["color"], o["description"]) for o in client.calls[0][1]["options"]] == list(PB.STATUS_OPTIONS)
assert all("updateProjectV2ItemFieldValue" in q for q, _v in client.calls[1:])
values = {v.get("value", {}).get("singleSelectOptionId") for _q, v in client.calls[1:]}
assert "NEW_In_Progress" in values and "NEW_QA" in values and "NEW_Ready" in values, values
# Idempotency after the update: the produced state carries the five options and every value.
post = json.loads(json.dumps(existing))
post["fields"]["Status"] = {
    "id": "F6", "data_type": "SINGLE_SELECT",
    "options": {name: "NEW_" + name.replace(" ", "_") for name, _c, _d in PB.STATUS_OPTIONS},
    "option_specs": [
        {"id": "NEW_" + name.replace(" ", "_"), "name": name,
         "color": color, "description": description}
        for name, color, description in PB.STATUS_OPTIONS
    ],
}
for item in post["items"]:
    key = item["fields"].get("Work package")
    desired_item = next((d for d in desired["items"] if d["key"] == key), None)
    if desired_item is not None:
        item["fields"]["Status"] = desired_item["fields"]["Status"]
plan2 = PB.build_sync_plan(desired, existing=post, project_id="PVT_x", owner="nonagenticai")
assert plan2["changed"] is False and plan2["mutations"] == [], plan2["mutations"]
# Fresh board: createProjectV2 yields GitHub's default fields (Status with 3 options); the
# sync updates the Status options in place instead of creating a duplicate field, then writes
# every item's Status with the new option ids.
create_plan = PB.build_sync_plan(desired, existing=None, owner="nonagenticai")
assert create_plan["project"]["action"] == "create"
class CreateClient:
    def __init__(self):
        self.calls = []
    def content_node_id(self, kind, number):
        return f"NODE_{kind}_{number}"
    def graphql(self, query, variables=None):
        variables = variables or {}
        self.calls.append((query, variables))
        if "createProjectV2(" in query:
            return {"createProjectV2": {"projectV2": {
                "id": "PVT_new", "number": 99, "title": desired["name"],
                "public": False, "url": ""}}}
        if "fields(first: 50)" in query:
            return {"node": {
                "id": "PVT_new", "title": desired["name"], "number": 99,
                "public": False, "url": "",
                "fields": {"nodes": [{
                    "id": "F_STATUS", "name": "Status", "dataType": "SINGLE_SELECT",
                    "options": [
                        {"id": "OLD_Todo", "name": "Todo", "color": "GRAY",
                         "description": "This item hasn't been started"},
                        {"id": "OLD_In Progress", "name": "In Progress", "color": "YELLOW",
                         "description": "This item is being actively worked on"},
                        {"id": "OLD_Done", "name": "Done", "color": "GREEN",
                         "description": "This item is completed"},
                    ]}]},
                "items": {"pageInfo": {"hasNextPage": False, "endCursor": None}, "nodes": []}}}
        if "updateProjectV2Field" in query:
            return {"updateProjectV2Field": {"projectV2Field": {
                "id": "F_STATUS", "name": "Status", "dataType": "SINGLE_SELECT",
                "options": [
                    {"id": "NEW_" + name.replace(" ", "_"), "name": name,
                     "color": color, "description": description}
                    for name, color, description in PB.STATUS_OPTIONS
                ]}}}
        if "createProjectV2Field" in query:
            opts = [
                {"id": f"OPT_{o['name']}", "name": o["name"], "color": o.get("color"),
                 "description": o.get("description")}
                for o in variables.get("options") or []
            ]
            return {"createProjectV2Field": {"projectV2Field": {
                "id": "F_" + str(variables.get("name")), "name": variables.get("name"),
                "dataType": variables.get("dataType"), "options": opts}}}
        if "addProjectV2ItemById" in query:
            return {"addProjectV2ItemById": {"item": {
                "id": "ITEM_" + str(variables.get("contentId"))}}}
        if "addProjectV2DraftIssue" in query:
            return {"addProjectV2DraftIssue": {"projectItem": {
                "id": "DRAFT_" + str(variables.get("title"))}}}
        if "updateProjectV2ItemFieldValue" in query:
            return {"updateProjectV2ItemFieldValue": {"projectV2Item": {
                "id": variables.get("itemId")}}}
        raise AssertionError("unexpected query: " + query[:80])
client2 = CreateClient()
PB.execute_sync(client2, create_plan, owner_id="O_x", existing=None)
created_names = [v.get("name") for q, v in client2.calls if "createProjectV2Field" in q]
assert "Status" not in created_names, created_names
assert any("updateProjectV2Field" in q and [o["name"] for o in v["options"]] ==
           ["Todo", "Ready", "In Progress", "QA", "Done"]
           for q, v in client2.calls)
status_writes = [v for q, v in client2.calls if "updateProjectV2ItemFieldValue" in q
                 and v.get("fieldId") == "F_STATUS"]
assert len(status_writes) == 9, len(status_writes)
ids = {w["value"]["singleSelectOptionId"] for w in status_writes}
assert "NEW_Ready" in ids and "NEW_In_Progress" in ids, ids
PY
    then
      :
    else
      bad "PB.14 Status option reconciliation / re-apply / execute_sync failed"; pb14=0
    fi
  else
    bad "PB.14 board projection failed (rc=$RC)"; pb14=0
  fi
  [ "$pb14" -eq 1 ] && ok "PB.14 every board sync ensures the Status single-select carries the owner's five options (Todo/Ready/In Progress/QA/Done with colours and descriptions), plans updateProjectV2Field when missing or incomplete, and re-applies every item's Status after the option update wipes values"
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
