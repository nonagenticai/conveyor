#!/usr/bin/env bash
# Offline harness for the issue-structure rework tool (ADR 0043 follow-up, issue #3849).
#
# Pure and offline: temporary plan/registry fixtures, a fake `gh` shim that serves a mutable
# state file and records every call; no network. Scenarios print `ok: <id>` and exit 0.
#
# @verify=ISR.1 a project-matched open unit gets its project label while ambiguous/unmatched stay put
# @verify=ISR.2 a matched work package with an anchor is labelled, nested and retitled; zero anchors creates nothing
# @verify=ISR.3 protected, non-unit, closed and ambiguous issues are untouched; anchor title normalised; stale wp not re-pointed
# @verify=ISR.4 dry-run issues zero writes; apply is idempotent and never rewrites a body
# @verify=ISR.5 report-check validates the committed report schema and accounting
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "issue_structure_rework.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|ISR.1|ISR.2|ISR.3|ISR.4|ISR.5) ;;
  *) echo "issue_structure_rework.sh: unknown scenario $only (want ISR.1..ISR.5 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/issue_structure_rework.py"
P1A="11111111-1111-4111-8111-111111111111"
P1B="22222222-2222-4222-8222-222222222222"
P1C="44444444-4444-4444-8444-444444444444"
P2A="33333333-3333-4333-8333-333333333333"
STALE="99999999-9999-4999-8999-999999999999"
export P1A P1B P1C P2A STALE
tmp=$(mktemp -d "${TMPDIR:-/tmp}/issue-structure-rework.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# fake gh: the ONLY gh on PATH. Reads serve the mutable state file; writes mutate it and are
# logged as `{"kind":"write","argv":[...]}`. Any body-writing flag is refused loudly.
fake_bin="$tmp/fake-bin"
mkdir -p "$fake_bin"
cat >"$fake_bin/gh" <<'PY'
#!/usr/bin/env python3
import json, os, sys

state_path = os.environ["FAKE_GH_STATE"]
log_path = os.environ["FAKE_GH_LOG"]
argv = sys.argv[1:]


def log(kind):
    with open(log_path, "a", encoding="utf-8") as handle:
        handle.write(json.dumps({"kind": kind, "argv": argv}) + "\n")


def fail(message):
    sys.stderr.write("fake gh: " + message + "\n")
    sys.exit(1)


if any(a in ("--body", "--body-file", "-b") for a in argv):
    log("body-write")
    fail("body write is forbidden")

try:
    with open(state_path, encoding="utf-8") as handle:
        state = json.load(handle)
except OSError:
    state = []


def save():
    with open(state_path, "w", encoding="utf-8") as handle:
        json.dump(state, handle, indent=1)


if argv and argv[0] == "api":
    if "--paginate" in argv and "--slurp" in argv:
        urls = [a for a in argv if a.startswith("repos/")]
        if not urls:
            fail("no url in api call")
        url = urls[0]
        issues = [i for i in state if "pull_request" not in i]
        if "state=open" in url and "labels=" not in url:
            selected = [i for i in issues if str(i.get("state", "")).upper() == "OPEN"]
        elif "state=all" in url and "labels=work-package" in url:
            selected = [
                i
                for i in issues
                if any(l.get("name") == "work-package" for l in i.get("labels", []))
            ]
        else:
            fail("unhandled read " + url)
        log("read")
        print(json.dumps([selected]))
        sys.exit(0)
    if "-X" in argv and "POST" in argv:
        sub_urls = [a for a in argv if a.endswith("/sub_issues")]
        if not sub_urls:
            fail("unhandled POST api call")
        anchor = int(sub_urls[0].split("/issues/")[1].split("/")[0])
        ids = [a for a in argv if a.startswith("sub_issue_id=")]
        if not ids:
            fail("no sub_issue_id")
        sub_id = int(ids[0].split("=", 1)[1])
        target = None
        for issue in state:
            if issue.get("id") == sub_id:
                target = issue
        if target is None:
            fail("unknown sub_issue_id %d" % sub_id)
        repo = sub_urls[0].split("/issues/")[0]
        target["parent_issue_url"] = "https://api.github.com/" + repo + "/issues/" + str(anchor)
        save()
        log("write")
        print("{}")
        sys.exit(0)
    fail("unhandled api call " + " ".join(argv))

if argv and argv[0] == "issue" and len(argv) > 1 and argv[1] == "edit":
    number = int(argv[2])
    issue = None
    for item in state:
        if int(item["number"]) == number:
            issue = item
    if issue is None:
        fail("unknown issue %d" % number)
    k = 3
    while k < len(argv):
        if argv[k] == "--repo":
            k += 2
            continue
        if argv[k] == "--add-label":
            name = argv[k + 1]
            names = [l.get("name") for l in issue.setdefault("labels", [])]
            if name not in names:
                issue["labels"].append({"name": name})
            k += 2
            continue
        if argv[k] == "--title":
            issue["title"] = argv[k + 1]
            k += 2
            continue
        fail("unhandled issue edit flag " + argv[k])
    save()
    log("write")
    print("https://github.com/nonagenticai/conveyor/issues/%d" % number)
    sys.exit(0)

fail("unhandled argv " + repr(argv))
PY
chmod +x "$fake_bin/gh"
export PATH="$fake_bin:$PATH"
export FAKE_GH_LOG="$tmp/gh.log"
export FAKE_GH_STATE="$tmp/state.json"
: >"$FAKE_GH_LOG"
if [ "$(command -v gh 2>/dev/null || true)" != "$fake_bin/gh" ]; then
  echo "issue_structure_rework.sh: fake gh is not first in PATH (got '$(command -v gh 2>/dev/null || true)')" >&2
  exit 2
fi

write_log() { cat "$FAKE_GH_LOG"; }
write_count() { grep -c '"kind": "write"' "$FAKE_GH_LOG" 2>/dev/null || true; }
reset_log() { : >"$FAKE_GH_LOG"; }

# shared plan + registry fixtures: two projects, four work packages; P1B and P1C share a topic.
cat >"$tmp/plan.json" <<JSON
{
  "schema": "conveyor-remediation-plan/v1",
  "measured_at": "2026-12-26",
  "projects": [
    {"id": "proj-t1", "key": "T1", "name": "First project", "tranche": 2,
     "declared_outputs": ["T1:alpha", "T1:beta", "T1:delta"]},
    {"id": "proj-t2", "key": "T2", "name": "Second project", "tranche": 3,
     "declared_outputs": ["T2:gamma"]}
  ],
  "wbs_nodes": [
    {"id": "$P1A", "kind": "work_package", "project_id": "proj-t1", "project_key": "T1",
     "title": "T1 — architecture contract and scope baseline",
     "outputs": ["T1:alpha"], "requirements": ["RQ-01"], "scenarios": ["T1.1"], "status": "open"},
    {"id": "$P1B", "kind": "work_package", "project_id": "proj-t1", "project_key": "T1",
     "title": "T1 — shared delivery topic phrase",
     "outputs": ["T1:beta"], "requirements": ["RQ-02"], "scenarios": ["T1.2"], "status": "open"},
    {"id": "$P1C", "kind": "work_package", "project_id": "proj-t1", "project_key": "T1",
     "title": "T1 — shared delivery topic phrase",
     "outputs": ["T1:delta"], "requirements": ["RQ-04"], "scenarios": ["T1.3"], "status": "open"},
    {"id": "$P2A", "kind": "work_package", "project_id": "proj-t2", "project_key": "T2",
     "title": "T2 — second project contract",
     "outputs": ["T2:gamma"], "requirements": ["RQ-03"], "scenarios": ["T2.1"], "status": "open"}
  ],
  "tranches": [
    {"number": 2, "name": "Foundations"},
    {"number": 3, "name": "Delivery"}
  ],
  "wbs_dependencies": [
    {"from": "$P1A", "to": "$P2A", "kind": "needs"}
  ]
}
JSON
cat >"$tmp/registry.json" <<'JSON'
{"schema": "issue-registry/v1", "provenance": {"tenant": "fixture", "source": "fixture", "generated_at": "2026-12-26T00:00:00Z"}, "issues": []}
JSON

# issues STATE_FILE — writes a JSON state list from a scenario expression.
fixture_state() { # outfile scenario
  python3 - "$1" "$2" "$P1A" "$P1B" "$P1C" "$STALE" <<'PY'
import json, sys
out, scenario, p1a, p1b, p1c, stale = sys.argv[1:7]


def issue(number, title, labels, state="OPEN", body="", dbid=None, parent=""):
    return {
        "number": number,
        "id": dbid if dbid is not None else 5000 + number,
        "title": title,
        "body": body,
        "state": state,
        "state_reason": "completed" if state == "CLOSED" else None,
        "labels": [{"name": label} for label in labels],
        "parent_issue_url": parent,
    }


if scenario == "ISR.1":
    rows = [
        issue(100, "T1 — plain delivery unit", ["unit", "status:ready"]),
        issue(101, "ambiguous unit", ["unit", "T1", "T2"]),
        issue(102, "fix: uncategorised unit", ["unit"]),
        issue(103, "T1 — wp matched but no anchor", ["unit", "T1"], body="uses T1:alpha"),
    ]
elif scenario == "ISR.2":
    rows = [
        issue(200, "T2 - Foundations - T1 - First project - WP0 - architecture contract and scope baseline - 11111111",
              ["work-package", "wp:" + p1a, "T1"]),
        issue(110, "fix: alpha contract work", ["unit", "T1"], body="refs T1:alpha"),
    ]
elif scenario == "ISR.2.noanchor":
    rows = [
        issue(110, "fix: alpha contract work", ["unit", "T1"], body="refs T1:alpha"),
    ]
elif scenario == "ISR.3":
    rows = [
        issue(201, "Off convention anchor", ["work-package", "wp:" + p1b]),
        issue(120, "T1 — decide something", ["unit", "T1", "decision"]),
        issue(121, "T1 rollup", ["rollup"]),
        issue(122, "Programme overview", ["programme"]),
        issue(123, "T1 — closed history", ["unit", "T1"], state="CLOSED"),
        issue(124, "superseded by #1", ["unit", "T1"]),
        issue(125, "T1 — shared delivery topic phrase", ["unit", "T1"]),
        issue(126, "T1 — stale label unit", ["unit", "T1", "wp:" + stale]),
    ]
elif scenario == "ISR.4":
    rows = [
        issue(200, "T2 - Foundations - T1 - First project - WP0 - architecture contract and scope baseline - 11111111",
              ["work-package", "wp:" + p1a, "T1"]),
        issue(100, "T1 — plain delivery unit", ["unit", "status:ready"]),
        issue(110, "fix: alpha contract work", ["unit", "T1"], body="refs T1:alpha"),
    ]
else:
    raise SystemExit("unknown scenario " + scenario)
json.dump(rows, open(out, "w"), indent=1)
PY
}

# assert_report REPORT EXPRESSION LABEL — runs a python assertion over the report JSON.
assert_report() {
  python3 - "$1" "$2" "$3" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
result = eval(sys.argv[2], {"report": report, "json": json, "env": __import__("os").environ})
if not result:
    print("FAIL: " + sys.argv[3])
    sys.exit(1)
PY
  [ $? -eq 0 ] || fail=1
}

assert_state() { # state-file expression label
  python3 - "$1" "$2" "$3" <<'PY'
import json, sys
state = json.load(open(sys.argv[1]))
result = eval(sys.argv[2], {"state": state, "json": json, "env": __import__("os").environ})
if not result:
    print("FAIL: " + sys.argv[3])
    sys.exit(1)
PY
  [ $? -eq 0 ] || fail=1
}

issues_by_number() { # state-file expression label
  python3 - "$1" "$2" "$3" <<'PY'
import json, sys
state = json.load(open(sys.argv[1]))
by = {int(i["number"]): i for i in state}
result = eval(sys.argv[2], {"by": by, "json": json, "env": __import__("os").environ})
if not result:
    print("FAIL: " + sys.argv[3])
    sys.exit(1)
PY
  [ $? -eq 0 ] || fail=1
}

# ── ISR.1 ───────────────────────────────────────────────────────────────────────────────────
if wants ISR.1; then
  s=0
  fixture_state "$FAKE_GH_STATE" ISR.1
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --report "$tmp/isr1.json" >/dev/null || { bad "ISR.1 tool exited non-zero"; s=1; }
  [ "$(write_count)" = "0" ] || { bad "ISR.1 dry-run issued a write"; s=1; }
  assert_report "$tmp/isr1.json" \
    'next(r for r in report["issues"] if r["number"]==100)["outcome"]=="changed" and [a["kind"] for a in next(r for r in report["issues"] if r["number"]==100)["actions"]]==["add_project_label"] and next(r for r in report["issues"] if r["number"]==100)["actions"][0]["label"]=="T1"' \
    "ISR.1 matched unit gets only the project label action" || s=1
  assert_report "$tmp/isr1.json" \
    'next(r for r in report["issues"] if r["number"]==101)["outcome"]=="ambiguous" and next(r for r in report["issues"] if r["number"]==101)["candidates"]==["T1","T2"] and next(r for r in report["issues"] if r["number"]==101)["actions"]==[]' \
    "ISR.1 conflicting labels ambiguous without action" || s=1
  assert_report "$tmp/isr1.json" \
    'next(r for r in report["issues"] if r["number"]==102)["outcome"]=="unmatched" and next(r for r in report["issues"] if r["number"]==102)["reason"]=="no_project_signal" and next(r for r in report["issues"] if r["number"]==102)["actions"]==[]' \
    "ISR.1 no-signal unit unmatched without action" || s=1
  assert_report "$tmp/isr1.json" \
    'next(r for r in report["issues"] if r["number"]==103)["outcome"]=="blocked_on_anchor" and [a["kind"] for a in next(r for r in report["issues"] if r["number"]==103)["pending_actions"]]==["add_wp_label","link_subissue","retitle_task"]' \
    "ISR.1 wp matched without anchor is blocked_on_anchor" || s=1
  assert_report "$tmp/isr1.json" 'report["summary"]["left_ambiguous"]==1 and report["summary"]["left_unmatched"]==1 and report["anchors"]["found"]==0' \
    "ISR.1 summary counts" || s=1
  [ "$s" = "0" ] && ok ISR.1 || true
fi

# ── ISR.2 ───────────────────────────────────────────────────────────────────────────────────
if wants ISR.2; then
  s=0
  # zero anchors: detect none, create none, report blocked_on_anchor
  fixture_state "$FAKE_GH_STATE" ISR.2.noanchor
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --report "$tmp/isr2-noanchor.json" >/dev/null || { bad "ISR.2 zero-anchor run non-zero"; s=1; }
  [ "$(write_count)" = "0" ] || { bad "ISR.2 zero-anchor run wrote to gh"; s=1; }
  assert_report "$tmp/isr2-noanchor.json" \
    'report["anchors"]["found"]==0 and report["anchors"]["by_wp"]=={} and report["summary"]["anchors_found"]==0' \
    "ISR.2 zero anchors detected" || s=1
  assert_report "$tmp/isr2-noanchor.json" \
    'next(r for r in report["issues"] if r["number"]==110)["outcome"]=="blocked_on_anchor" and report["summary"]["outcomes"]["blocked_on_anchor"]==1' \
    "ISR.2 zero anchors reports blocked_on_anchor" || s=1
  assert_state "$FAKE_GH_STATE" \
    'len([i for i in state if any(l["name"]=="work-package" for l in i["labels"])])==0' \
    "ISR.2 no anchor was created" || s=1

  # anchor exists: label + sub-issue link + task title; second apply is zero writes
  fixture_state "$FAKE_GH_STATE" ISR.2
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --apply --verify-idempotent --report "$tmp/isr2-apply.json" >/dev/null \
    || { bad "ISR.2 apply exited non-zero"; s=1; }
  assert_report "$tmp/isr2-apply.json" \
    'report["apply"]["performed"] is True and report["apply"]["failed"]==[] and report["apply"]["planned_count"]==3 and report["apply"]["applied_count"]==3' \
    "ISR.2 three actions applied" || s=1
  assert_report "$tmp/isr2-apply.json" \
    'report["apply"]["idempotence_rerun"]["pending_actions"]==0 and report["apply"]["idempotence_rerun"]["pending_changes"]==0' \
    "ISR.2 idempotence rerun is zero" || s=1
  issues_by_number "$FAKE_GH_STATE" \
    '"wp:"+env["P1A"] in [l["name"] for l in by[110]["labels"]] and by[110]["title"]=="T2 - Foundations - T1 - First project - WP0 - architecture contract and scope baseline - IS0 - fix: alpha contract work - 11111111" and by[110]["parent_issue_url"].endswith("/issues/200")' \
    "ISR.2 issue labelled, nested and retitled" || s=1
  assert_report "$tmp/isr2-apply.json" \
    'sorted(a["kind"] for a in report["apply"]["applied"])==["add_wp_label","link_subissue","retitle_task"]' \
    "ISR.2 applied action kinds" || s=1
  before=$(write_count)
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --apply --verify-idempotent --report "$tmp/isr2-second.json" >/dev/null \
    || { bad "ISR.2 second apply exited non-zero"; s=1; }
  [ "$(write_count)" = "0" ] || { bad "ISR.2 second apply wrote to gh ($(write_count) writes)"; s=1; }
  assert_report "$tmp/isr2-second.json" \
    'report["summary"]["changed_issues"]==0 and report["summary"]["actions_planned_total"]==0' \
    "ISR.2 second apply plans zero actions" || s=1
  [ "$s" = "0" ] && ok ISR.2 || true
fi

# ── ISR.3 ───────────────────────────────────────────────────────────────────────────────────
if wants ISR.3; then
  s=0
  fixture_state "$FAKE_GH_STATE" ISR.3
  reset_log
  cp "$FAKE_GH_STATE" "$tmp/isr3-before.json"
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --apply --verify-idempotent --report "$tmp/isr3.json" >/dev/null \
    || { bad "ISR.3 apply exited non-zero"; s=1; }
  assert_report "$tmp/isr3.json" \
    'report["apply"]["applied_count"]==2 and sorted(a["kind"] for a in report["apply"]["applied"])==["add_project_label","retitle_anchor"]' \
    "ISR.3 only the off-convention anchor changed" || s=1
  issues_by_number "$FAKE_GH_STATE" \
    'by[201]["title"]=="T2 - Foundations - T1 - First project - WP1 - shared delivery topic phrase - 22222222" and "T1" in [l["name"] for l in by[201]["labels"]]' \
    "ISR.3 anchor title normalised to the readable convention and project label added" || s=1
  issues_by_number "$FAKE_GH_STATE" \
    'by[120]["title"]=="T1 — decide something" and by[121]["title"]=="T1 rollup" and by[122]["title"]=="Programme overview" and by[123]["title"]=="T1 — closed history" and by[124]["title"]=="superseded by #1" and by[125]["title"]=="T1 — shared delivery topic phrase" and by[126]["title"]=="T1 — stale label unit"' \
    "ISR.3 protected/non-unit/closed/ambiguous/stale titles untouched" || s=1
  assert_report "$tmp/isr3.json" \
    'next(r for r in report["issues"] if r["number"]==120)["outcome"]=="protected" and next(r for r in report["issues"] if r["number"]==121)["outcome"]=="protected" and next(r for r in report["issues"] if r["number"]==122)["outcome"]=="protected" and next(r for r in report["issues"] if r["number"]==124)["outcome"]=="protected"' \
    "ISR.3 protected outcomes" || s=1
  assert_report "$tmp/isr3.json" \
    'next(r for r in report["issues"] if r["number"]==125)["outcome"]=="ambiguous" and sorted(next(r for r in report["issues"] if r["number"]==125)["candidates"])==sorted([env["P1B"], env["P1C"]])' \
    "ISR.3 shared-topic work package ambiguous" || s=1
  assert_report "$tmp/isr3.json" \
    'next(r for r in report["issues"] if r["number"]==126)["outcome"]=="unmatched" and next(r for r in report["issues"] if r["number"]==126)["reason"]=="stale_wp_label"' \
    "ISR.3 stale wp label reported stale_wp_label" || s=1
  issues_by_number "$FAKE_GH_STATE" \
    '"wp:"+env["STALE"] in [l["name"] for l in by[126]["labels"]] and len([l for l in by[126]["labels"] if l["name"].startswith("wp:")])==1' \
    "ISR.3 stale wp label never re-pointed or stacked" || s=1
  issues_by_number "$FAKE_GH_STATE" \
    'by[123]["state"]=="CLOSED" and by[123]["title"]=="T1 — closed history" and [l["name"] for l in by[123]["labels"]]==["unit","T1"]' \
    "ISR.3 closed issue untouched" || s=1
  assert_report "$tmp/isr3.json" \
    'all(r["number"]!=123 for r in report["issues"])' \
    "ISR.3 closed issue not even examined as open" || s=1
  # no write call ever named a protected/closed issue number
  python3 - "$FAKE_GH_LOG" <<'PY' || fail=1
import json, sys
writes = [json.loads(l) for l in open(sys.argv[1]) if json.loads(l)["kind"] == "write"]
bad = [w for w in writes if any(x in ("120", "121", "122", "123", "124", "125", "126") for x in w["argv"])]
if bad:
    print("FAIL: ISR.3 a write named a protected/closed issue: %r" % bad)
    sys.exit(1)
PY
  [ "$s" = "0" ] && ok ISR.3 || true
fi

# ── ISR.4 ───────────────────────────────────────────────────────────────────────────────────
if wants ISR.4; then
  s=0
  fixture_state "$FAKE_GH_STATE" ISR.4
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --report "$tmp/isr4-dry.json" >/dev/null || { bad "ISR.4 dry-run exited non-zero"; s=1; }
  [ "$(write_count)" = "0" ] || { bad "ISR.4 dry-run issued writes"; s=1; }
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --apply --verify-idempotent --report "$tmp/isr4-apply1.json" >/dev/null \
    || { bad "ISR.4 first apply exited non-zero"; s=1; }
  first_writes=$(write_count)
  [ "$first_writes" -gt 0 ] || { bad "ISR.4 first apply made no writes"; s=1; }
  if grep -q '"body-write"' "$FAKE_GH_LOG"; then
    bad "ISR.4 apply attempted a body write"
    s=1
  fi
  # no write argv names --body or --body-file
  if python3 - "$FAKE_GH_LOG" <<'PY'
import json, sys
for line in open(sys.argv[1]):
    row = json.loads(line)
    if row["kind"] == "write" and any(a in ("--body", "--body-file", "-b") for a in row["argv"]):
        sys.exit(1)
PY
  then :; else bad "ISR.4 a write argv named a body flag"; s=1; fi
  reset_log
  $M --repo nonagenticai/conveyor --plan "$tmp/plan.json" --registry "$tmp/registry.json" \
    --apply --verify-idempotent --report "$tmp/isr4-apply2.json" >/dev/null \
    || { bad "ISR.4 second apply exited non-zero"; s=1; }
  [ "$(write_count)" = "0" ] || { bad "ISR.4 second apply issued writes"; s=1; }
  assert_report "$tmp/isr4-apply1.json" \
    'report["apply"]["applied_count"]==4 and report["apply"]["failed"]==[] and report["apply"]["write_calls"]==4' \
    "ISR.4 first apply writes planned actions only (4 calls, 4 actions)" || s=1
  assert_report "$tmp/isr4-apply2.json" \
    'report["apply"]["applied_count"]==0 and report["summary"]["actions_planned_total"]==0 and report["apply"]["write_calls"]==0' \
    "ISR.4 second apply is zero writes" || s=1
  [ "$s" = "0" ] && ok ISR.4 || true
fi

# ── ISR.5 ───────────────────────────────────────────────────────────────────────────────────
if wants ISR.5; then
  s=0
  REPORT="docs/evidence/lineage/issue-structure-rework-2026-12-27.json"
  if [ ! -f "$REPORT" ]; then
    bad "ISR.5 committed report missing: $REPORT"
    s=1
  else
    $M --report-check "$REPORT" >/dev/null || { bad "ISR.5 --report-check refused the committed report"; s=1; }
    python3 - "$REPORT" "$tmp/tampered.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
report["summary"]["open_issues_examined"] = report["summary"]["open_issues_examined"] + 1
json.dump(report, open(sys.argv[2], "w"))
PY
    if $M --report-check "$tmp/tampered.json" >/dev/null 2>&1; then
      bad "ISR.5 tampered report was accepted"
      s=1
    fi
  fi
  [ "$s" = "0" ] && ok ISR.5 || true
fi

exit "$fail"
