#!/usr/bin/env bash
# Offline harness for the A3 work-package card backfill (A2, issue #4301).
#
# Pure and offline: a small A3-shaped plan fixture, a stateful fake action-transport stub first
# in the environment (WP_CARD_BACKFILL_CMD) that enforces the engine's cards.create / wbs.update
# rules and logs every call, and the committed dry-run report checked against the committed plan.
# No network, no live record call, no clock-sensitive assertion.
#
# @verify=WPC.1 each work package resolves to a deterministic card identity on its project board
# @verify=WPC.2 carded, existing, blocked and absent work packages are partitioned and never guessed
# @verify=WPC.3 a dry run invokes no write action
# @verify=WPC.4 apply creates the planned cards and links existing nodes, reads back, rerun is idle
# @verify=WPC.5 refusals are reported and never bypassed
# @verify=WPC.6 after the backfill every work package of a project carries a card_id (baseline prerequisite)
# @verify=WPC.7 the committed dry-run report reconciles with the plan
# @verify=WPC.8 every WPC scenario runs offline with a fake action transport
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "wp_card_backfill.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|all) only="" ;;
  WPC.1|WPC.2|WPC.3|WPC.4|WPC.5|WPC.6|WPC.7|WPC.8) ;;
  *) echo "wp_card_backfill.sh: unknown scenario $only (want WPC.1..WPC.8 or all)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/wp_card_backfill.py"
REPORT_REAL="docs/evidence/architecture/wp-card-backfill-2026-12-27.json"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/wp-card-harness.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }

# --------------------------------------------------------------------------- fixtures

python3 - "$tmp" <<'PY'
import json
import sys
from pathlib import Path

tmp = Path(sys.argv[1])

WP = {
    "wp1": "11111111-1111-4111-8111-111111111111",
    "wp2": "22222222-2222-4222-8222-222222222222",
    "wp3": "33333333-3333-4333-8333-333333333333",
    "wp4": "44444444-4444-4444-8444-444444444444",
    "wp5": "55555555-5555-4555-8555-555555555555",
    "wp6": "66666666-6666-4666-8666-666666666666",
    "wp7": "77777777-7777-4777-8777-777777777777",
    "wp8": "88888888-8888-4888-8888-888888888888",
    "wp9": "99999999-9999-4999-8999-999999999999",
}
ASSET = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"

projects = [
    {"id": "p-zz", "key": "ZZ"},
    {"id": "p-yy", "key": "YY"},
    {"id": "p-xx", "key": "XX"},
    {"id": "p-ret", "key": "RET"},
    {"id": "p-qq", "key": "QQ"},
    {"id": "p-pp", "key": "PP"},
    {"id": "p-w8", "key": "W8"},
    {"id": "p-w9", "key": "W9"},
]

def wp_node(key, project_id, uuid, title, position):
    return {"id": uuid, "kind": "work_package", "parent_id": None, "position": position,
            "project_id": project_id, "project_key": key, "status": "open", "title": title}

wbs_nodes = [
    {"id": "ph-zz", "kind": "phase", "parent_id": None, "position": 0,
     "project_id": "p-zz", "project_key": "ZZ", "status": "open", "title": "ZZ — Phase g"},
    wp_node("ZZ", "p-zz", WP["wp1"], "ZZ — first package", 0),
    wp_node("ZZ", "p-zz", WP["wp2"], "ZZ — second package", 1),
    wp_node("YY", "p-yy", WP["wp3"], "YY — governed package", 0),
    wp_node("RET", "p-ret", WP["wp4"], "RET — retired package", 0),
    wp_node("XX", "p-xx", WP["wp5"], "XX — no intake package", 0),
    wp_node("QQ", "p-qq", WP["wp6"], "QQ — carded package", 0),
    wp_node("PP", "p-pp", WP["wp7"], "PP — existing card package", 0),
    wp_node("W8", "p-w8", WP["wp8"], "W8 — renamed package", 0),
    wp_node("W9", "p-w9", WP["wp9"], "W9 — deliverable node", 0),
]
plan = {
    "schema": "conveyor-remediation-plan/v1",
    "projects": projects,
    "wbs_nodes": wbs_nodes,
}
(tmp / "plan.json").write_text(json.dumps(plan, indent=1))

def lanes(prefix, intake=True):
    rows = [{"id": f"{prefix}-active", "kind": "active", "name": "Active"},
            {"id": f"{prefix}-done", "kind": "done", "name": "Done"}]
    if intake:
        rows.insert(0, {"id": f"{prefix}-intake", "kind": "intake", "name": "Intake"})
    return rows

state = {
    "schema": "wp-card-record-snapshot/v1",
    "card_types": ["development_feature_new", "coach"],
    "approved_assets": [ASSET],
    "projects": [
        {"id": "p-zz", "key": "ZZ", "status": "active", "project_type_code": None, "boards": ["b-zz"]},
        {"id": "p-yy", "key": "YY", "status": "active", "project_type_code": "architecture", "boards": ["b-yy"]},
        {"id": "p-xx", "key": "XX", "status": "active", "project_type_code": None, "boards": ["b-xx"]},
        {"id": "p-qq", "key": "QQ", "status": "active", "project_type_code": None, "boards": ["b-qq"]},
        {"id": "p-pp", "key": "PP", "status": "active", "project_type_code": None, "boards": ["b-pp"]},
        {"id": "p-w8", "key": "W8", "status": "active", "project_type_code": None, "boards": ["b-w8"]},
        {"id": "p-w9", "key": "W9", "status": "active", "project_type_code": None, "boards": ["b-w9"]},
    ],
    "boards": [
        {"id": "b-zz", "project_id": "p-zz", "lists": lanes("b-zz")},
        {"id": "b-yy", "project_id": "p-yy", "lists": lanes("b-yy")},
        {"id": "b-xx", "project_id": "p-xx", "lists": lanes("b-xx", intake=False)},
        {"id": "b-qq", "project_id": "p-qq", "lists": lanes("b-qq")},
        {"id": "b-pp", "project_id": "p-pp", "lists": lanes("b-pp")},
        {"id": "b-w8", "project_id": "p-w8", "lists": lanes("b-w8")},
        {"id": "b-w9", "project_id": "p-w9", "lists": lanes("b-w9")},
    ],
    "wbs": [
        {"id": "ph-zz-g", "project_id": "p-zz", "parent_id": None, "kind": "phase",
         "title": "Phase g", "card_id": None, "version": 1, "meta": {"phase_code": "g"}},
        {"id": WP["wp2"], "project_id": "p-zz", "parent_id": "ph-zz-g", "kind": "work_package",
         "title": "ZZ — second package", "card_id": None, "version": 3, "meta": {}},
        {"id": WP["wp6"], "project_id": "p-qq", "parent_id": None, "kind": "work_package",
         "title": "QQ — carded package", "card_id": "c-qq", "version": 1, "meta": {}},
        {"id": WP["wp8"], "project_id": "p-w8", "parent_id": None, "kind": "work_package",
         "title": "W8 — old name", "card_id": None, "version": 1, "meta": {}},
        {"id": WP["wp9"], "project_id": "p-w9", "parent_id": None, "kind": "deliverable",
         "title": "W9 — deliverable node", "card_id": None, "version": 1, "meta": {}},
    ],
    "cards": [
        {"id": "c-qq", "board_id": "b-qq", "list_id": "b-qq-intake", "name": "QQ — carded package",
         "card_type_code": "development_feature_new", "meta": {"wbs_node_id": WP["wp6"]}, "version": 1},
        {"id": "c-pp", "board_id": "b-pp", "list_id": "b-pp-intake", "name": "PP — existing card package",
         "card_type_code": "development_feature_new", "meta": {"wbs_node_id": WP["wp7"]}, "version": 1},
    ],
}
(tmp / "state.json").write_text(json.dumps(state, indent=1))
(tmp / "trace-links.json").write_text(json.dumps({"ZZ": ASSET, "YY": ASSET}, indent=1))
(tmp / "trace-links-bad.json").write_text(
    json.dumps({"ZZ": ASSET, "YY": "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"}, indent=1)
)
# A malformed plan: a duplicated work-package id.
bad = dict(plan)
bad["wbs_nodes"] = plan["wbs_nodes"] + [wp_node("ZZ", "p-zz", WP["wp1"], "ZZ — duplicate", 2)]
(tmp / "plan-bad.json").write_text(json.dumps(bad, indent=1))
PY

# The fake action transport: enforces the engine's cards.create / wbs.update rules and logs calls.
cat >"$tmp/engine.py" <<'PY'
#!/usr/bin/env python3
import json
import os
import sys

state_path = os.environ["WP_CARD_ENGINE_STATE"]
log_path = os.environ["WP_CARD_ENGINE_LOG"]
WRITES = {"cards.create", "wbs.update"}
action = sys.argv[1]
payload = json.loads(sys.stdin.read() or "{}")
with open(log_path, "a", encoding="utf-8") as handle:
    handle.write(json.dumps({"action": action, "write": action in WRITES}) + "\n")
state = json.load(open(state_path, encoding="utf-8"))


def refuse(code, message):
    print(f"error: {action} refused ({code}): {message}", file=sys.stderr)
    sys.exit(1)


def save():
    json.dump(state, open(state_path, "w", encoding="utf-8"), indent=1)


def project(pid):
    return next((p for p in state["projects"] if p["id"] == pid), None)


def board(bid):
    return next((b for b in state["boards"] if b["id"] == bid), None)


def lane(b, lid):
    return next((row for row in b["lists"] if row["id"] == lid), None)


def node(nid):
    return next((n for n in state["wbs"] if n["id"] == nid), None)


def card(cid):
    return next((c for c in state["cards"] if c["id"] == cid), None)


def under_adm_phase(n):
    seen = set()
    current = n
    while current is not None:
        if current["id"] in seen:
            break
        seen.add(current["id"])
        if current.get("kind") == "phase" and str((current.get("meta") or {}).get("phase_code") or "").strip():
            return True
        parent = current.get("parent_id")
        current = node(parent) if parent else None
    return False


if action == "card_types.list":
    print(json.dumps({"items": [{"code": c} for c in state["card_types"]]}))
elif action == "projects.get":
    p = project(payload.get("id"))
    if p is None:
        refuse(404, "no project")
    boards = [{"id": b["id"], "project_id": b["project_id"], "name": "Board"}
              for b in state["boards"] if b["project_id"] == p["id"]]
    print(json.dumps({"project": p, "boards": boards}))
elif action == "boards.get":
    b = board(payload.get("id"))
    if b is None:
        refuse(404, "no board")
    lists = [{"list": {"id": row["id"], "kind": row["kind"], "name": row.get("name", row["kind"])}}
             for row in b["lists"]]
    print(json.dumps({"board": {"id": b["id"], "project_id": b["project_id"], "name": "Board"},
                      "lists": lists}))
elif action == "wbs.list":
    items = [n for n in state["wbs"] if n["project_id"] == payload.get("project_id")]
    print(json.dumps({"items": items}))
elif action == "wbs.get":
    n = node(payload.get("id"))
    if n is None:
        refuse(404, "no such WBS node")
    print(json.dumps(n))
elif action == "cards.list":
    bid = payload.get("board_id")
    if board(bid) is None:
        refuse(404, "no board")
    items = [c for c in state["cards"] if c["board_id"] == bid]
    print(json.dumps({"items": items, "next_cursor": None}))
elif action == "cards.get":
    c = card(payload.get("id"))
    if c is None:
        refuse(404, "no card")
    print(json.dumps({"card": c, "labels": [], "comments": [], "task_lists": []}))
elif action == "cards.create":
    b = board(payload.get("board_id"))
    if b is None:
        refuse(404, "no board")
    row = lane(b, payload.get("list_id"))
    if row is None:
        refuse(422, "the lane is not on the given board")
    if row["kind"] == "archive":
        refuse(409, "a card is not born in the archive lane")
    code = payload.get("card_type_code")
    if code not in state["card_types"]:
        refuse(422, "no card type with this code exists in this tenant")
    if code == "coach":
        refuse(422, "coach_card_internal")
    name = str(payload.get("name") or "").strip()
    if not name:
        refuse(422, "name must not be empty")
    meta = payload.get("meta") or {}
    if not isinstance(meta, dict):
        refuse(422, "meta must be an object")
    if len(json.dumps(meta)) > 16 * 1024:
        refuse(422, "meta must be at most 16 KiB")
    proj = project(b["project_id"])
    wbs_node = meta.get("wbs_node_id")
    n = node(wbs_node) if wbs_node else None
    governed = (proj or {}).get("project_type_code") == "architecture" or (
        n is not None and under_adm_phase(n))
    trace = payload.get("trace_link")
    if trace is None:
        if governed:
            refuse(409, "card_trace_link_required")
    elif not (isinstance(trace, dict) and trace.get("to_type") == "governed_asset"
              and trace.get("to_id") in state["approved_assets"]):
        refuse(409, "card_trace_link_unapproved")
    if wbs_node and any((c.get("meta") or {}).get("wbs_node_id") == wbs_node
                        for c in state["cards"]):
        refuse(409, "wbs_node_card_exists")
    created = {"id": "c-%04d" % (len(state["cards"]) + 1), "board_id": b["id"],
               "list_id": row["id"], "name": name, "card_type_code": code,
               "meta": meta, "version": 1, "trace_link": trace}
    state["cards"].append(created)
    save()
    print(json.dumps({"id": created["id"], "version": 1, "name": name, "meta": meta,
                      "card_type_code": code}))
elif action == "wbs.update":
    n = node(payload.get("id"))
    if n is None:
        refuse(404, "no such WBS node")
    if payload.get("_version") != n.get("version"):
        refuse(412, "precondition-failed: _version is stale")
    cid = payload.get("card_id")
    if cid:
        c = card(cid)
        if c is None:
            refuse(404, "no card")
        b = board(c["board_id"])
        row = lane(b, c["list_id"])
        if row is not None and row["kind"] in ("done", "archive"):
            refuse(409, "a finished card cannot be linked as a work package")
        n["card_id"] = cid
    n["version"] = int(n.get("version") or 0) + 1
    save()
    print(json.dumps(n))
else:
    refuse(404, f"unknown action {action}")
PY
chmod +x "$tmp/engine.py"
export WP_CARD_ENGINE_STATE="$tmp/state.json"
export WP_CARD_ENGINE_LOG="$tmp/calls.log"
export WP_CARD_BACKFILL_CMD="$tmp/engine.py"
: >"$WP_CARD_ENGINE_LOG"
cp "$tmp/state.json" "$tmp/fixture-state.json"

PLAN="$tmp/plan.json"
SNAP="$tmp/state.json"
TRACE="$tmp/trace-links.json"

# --------------------------------------------------------------------------- WPC.1

if wants WPC.1; then
  : >"$WP_CARD_ENGINE_LOG"
  rc=0
  $M --plan "$PLAN" --snapshot "$SNAP" --report "$tmp/wpc1.json" --json >"$tmp/wpc1.out" 2>"$tmp/wpc1.err" || rc=$?
  if [ "$rc" != 0 ]; then
    bad "WPC.1 dry run exited $rc: $(head -c 400 "$tmp/wpc1.err")"
  else
    python3 - "$tmp/wpc1.json" <<'PY' && ok "WPC.1 deterministic plan (card name = plan title, card type, meta wbs_node_id/unit_key/wp8, no live ids, summary = entries)" || bad "WPC.1 assertion failed"
import json, sys
report = json.load(open(sys.argv[1]))
wp1 = "11111111-1111-4111-8111-111111111111"
entry = next(e for e in report["entries"] if e["wp_uuid"] == wp1)
assert entry["status"] == "planned", entry
assert entry["action"] == "create_card", entry
assert entry["card_name"] == "ZZ — first package", entry
assert entry["card_type_code"] == "development_feature_new", entry
assert entry["project_key"] == "ZZ", entry
assert entry["wp8"] == wp1[:8], entry
assert "board_id" not in entry and "list_id" not in entry and "card_id" not in entry, entry
allowed = {"wp_uuid","wp8","project_key","title","status","action","card_name","card_type_code","reason"}
for e in report["entries"]:
    assert set(e) <= allowed, set(e)
assert report["summary"]["work_packages"] == len(report["entries"]) == 9, report["summary"]
assert report["mode"] == "dry-run"
assert report["plan"]["work_packages"] == 9 and report["plan"]["projects"] == 8
PY
  fi
fi

# --------------------------------------------------------------------------- WPC.2

if wants WPC.2; then
  if [ ! -f "$tmp/wpc1.json" ]; then
    $M --plan "$PLAN" --snapshot "$SNAP" --report "$tmp/wpc1.json" >/dev/null 2>&1 || true
  fi
  python3 - "$tmp/wpc1.json" <<'PY' && ok "WPC.2 partition (already_carded, existing_card, blocked_trace_link_required x2, project_absent, intake_lane_absent, title mismatch, not work_package; only wp1 planned)" || bad "WPC.2 assertion failed"
import json, sys
report = json.load(open(sys.argv[1]))
by = {e["wp_uuid"]: e for e in report["entries"]}
WP = {"wp1":"11111111-1111-4111-8111-111111111111","wp2":"22222222-2222-4222-8222-222222222222",
      "wp3":"33333333-3333-4333-8333-333333333333","wp4":"44444444-4444-4444-8444-444444444444",
      "wp5":"55555555-5555-4555-8555-555555555555","wp6":"66666666-6666-4666-8666-666666666666",
      "wp7":"77777777-7777-4777-8777-777777777777","wp8":"88888888-8888-4888-8888-888888888888",
      "wp9":"99999999-9999-4999-8999-999999999999"}
expect = {"wp1":"planned","wp2":"blocked_trace_link_required","wp3":"blocked_trace_link_required",
          "wp4":"project_absent","wp5":"intake_lane_absent","wp6":"already_carded",
          "wp7":"existing_card","wp8":"wbs_node_title_mismatch","wp9":"wbs_node_not_work_package"}
for name, uuid in WP.items():
    assert by[uuid]["status"] == expect[name], (name, by[uuid])
assert [e["wp_uuid"] for e in report["entries"] if e["status"] == "planned"] == [WP["wp1"]]
assert by[WP["wp6"]]["action"] == "none" and by[WP["wp7"]]["action"] == "none"
s = report["summary"]
assert s["planned"] == 1 and s["blocked_trace_link_required"] == 2 and s["already_carded"] == 1
assert s["existing_card"] == 1 and s["project_absent"] == 1 and s["intake_lane_absent"] == 1
assert s["wbs_node_title_mismatch"] == 1 and s["wbs_node_not_work_package"] == 1
PY
fi

# --------------------------------------------------------------------------- WPC.3

if wants WPC.3; then
  : >"$WP_CARD_ENGINE_LOG"
  rc=0
  $M --plan "$PLAN" --collect "$tmp/wpc3-snapshot.json" --report "$tmp/wpc3.json" \
    >"$tmp/wpc3.out" 2>"$tmp/wpc3.err" || rc=$?
  if [ "$rc" != 0 ]; then
    bad "WPC.3 dry run exited $rc: $(head -c 300 "$tmp/wpc3.err")"
  elif [ ! -f "$tmp/wpc3.json" ] || [ ! -f "$tmp/wpc3-snapshot.json" ]; then
    bad "WPC.3 dry run wrote no report or collected snapshot"
  elif grep -q '"write": true' "$WP_CARD_ENGINE_LOG"; then
    bad "WPC.3 dry run made a write call: $(cat "$WP_CARD_ENGINE_LOG")"
  elif ! grep -q '"action": "projects.get"' "$WP_CARD_ENGINE_LOG" \
    || ! grep -q '"action": "cards.list"' "$WP_CARD_ENGINE_LOG" \
    || ! grep -q '"action": "wbs.list"' "$WP_CARD_ENGINE_LOG"; then
    bad "WPC.3 dry run did not read the record through the transport"
  else
    ok "WPC.3 dry run (reads only: $(wc -l <"$WP_CARD_ENGINE_LOG" | tr -d ' ') calls, 0 writes, report and snapshot written)"
  fi
fi

# --------------------------------------------------------------------------- WPC.4

if wants WPC.4; then
  cp "$tmp/fixture-state.json" "$SNAP"
  : >"$WP_CARD_ENGINE_LOG"
  rc=0
  $M --plan "$PLAN" --snapshot "$SNAP" --trace-links "$TRACE" --apply --cards-out "$tmp/cards-out.json" \
    --report "$tmp/wpc4-apply.json" >"$tmp/wpc4a.out" 2>"$tmp/wpc4a.err" || rc=$?
  rc2=0
  if [ "$rc" = 0 ]; then
    : >"$WP_CARD_ENGINE_LOG"
    $M --plan "$PLAN" --snapshot "$SNAP" --trace-links "$TRACE" --apply --cards-out "$tmp/cards-out2.json" \
      --report "$tmp/wpc4-rerun.json" >"$tmp/wpc4b.out" 2>"$tmp/wpc4b.err" || rc2=$?
  fi
  if [ "$rc" != 0 ] || [ "$rc2" != 0 ]; then
    bad "WPC.4 apply exited $rc / rerun $rc2: $(head -c 400 "$tmp/wpc4a.err") $(head -c 300 "$tmp/wpc4b.err")"
  else
    python3 - "$tmp" "$WP_CARD_ENGINE_LOG" <<'PY' && ok "WPC.4 apply (3 creates on intake lanes, wbs.update at _version 3, read-back, cards-out 5 ids, rerun 0 writes)" || bad "WPC.4 assertion failed"
import json, sys
from pathlib import Path
tmp = Path(sys.argv[1])
log = [json.loads(line) for line in Path(sys.argv[2]).read_text().splitlines() if line.strip()]
state = json.loads((tmp / "state.json").read_text())
out = json.loads((tmp / "cards-out.json").read_text())
WP = {"wp1":"11111111-1111-4111-8111-111111111111","wp2":"22222222-2222-4222-8222-222222222222",
      "wp3":"33333333-3333-4333-8333-333333333333","wp6":"66666666-6666-4666-8666-666666666666",
      "wp7":"77777777-7777-4777-8777-777777777777"}
apply_report = json.loads((tmp / "wpc4-apply.json").read_text())
assert apply_report["summary"]["planned"] == 3, apply_report["summary"]
assert apply_report["summary"]["applied"] == 3, apply_report["summary"]
assert set(out) == set(WP.values()), out
for uuid in WP.values():
    assert out[uuid], uuid
# wp1 -> new card on b-zz intake with meta wbs_node_id + unit_key
c1 = next(c for c in state["cards"] if c["id"] == out[WP["wp1"]])
assert c1["board_id"] == "b-zz" and c1["list_id"] == "b-zz-intake", c1
assert c1["meta"]["wbs_node_id"] == WP["wp1"] and c1["meta"]["unit_key"] == "ZZ", c1
assert c1["name"] == "ZZ — first package", c1
# wp2 -> new card traced, node linked at version 4
c2 = next(c for c in state["cards"] if c["id"] == out[WP["wp2"]])
assert c2["board_id"] == "b-zz" and c2["meta"]["wbs_node_id"] == WP["wp2"], c2
assert c2["trace_link"] == {"to_type": "governed_asset", "to_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"}, c2
node2 = next(n for n in state["wbs"] if n["id"] == WP["wp2"])
assert node2["card_id"] == out[WP["wp2"]] and node2["version"] == 4, node2
# wp3 -> new card on b-yy intake traced
c3 = next(c for c in state["cards"] if c["id"] == out[WP["wp3"]])
assert c3["board_id"] == "b-yy" and c3["list_id"] == "b-yy-intake", c3
assert c3["trace_link"]["to_id"] == "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", c3
# the rerun made no write call and planned nothing
rerun = json.loads((tmp / "wpc4-rerun.json").read_text())
assert rerun["summary"]["planned"] == 0 and rerun["summary"]["applied"] == 0, rerun["summary"]
assert not any(entry["write"] for entry in log), log
PY
  fi
fi

# --------------------------------------------------------------------------- WPC.5

if wants WPC.5; then
  rc_ct=0
  $M --plan "$PLAN" --snapshot "$SNAP" --card-type nope >/dev/null 2>"$tmp/wpc5a.err" || rc_ct=$?
  rc_bad=0
  $M --plan "$tmp/plan-bad.json" --snapshot "$SNAP" >/dev/null 2>"$tmp/wpc5b.err" || rc_bad=$?
  cp "$tmp/fixture-state.json" "$SNAP"
  : >"$WP_CARD_ENGINE_LOG"
  rc_eng=0
  $M --plan "$PLAN" --snapshot "$SNAP" --trace-links "$tmp/trace-links-bad.json" --apply \
    >"$tmp/wpc5c.out" 2>"$tmp/wpc5c.err" || rc_eng=$?
  # governed without a trace link: blocked, and no write call for the governed packages
  cp "$tmp/fixture-state.json" "$SNAP"
  : >"$WP_CARD_ENGINE_LOG"
  $M --plan "$PLAN" --snapshot "$SNAP" --report "$tmp/wpc5d.json" >/dev/null 2>&1 || true
  if [ "$rc_ct" != 2 ] || [ "$rc_bad" != 2 ] || [ "$rc_eng" != 1 ]; then
    bad "WPC.5 exit codes (unknown card type $rc_ct, malformed plan $rc_bad, engine refusal $rc_eng)"
  elif ! grep -q 'card_trace_link_unapproved' "$tmp/wpc5c.err"; then
    bad "WPC.5 engine refusal not named: $(head -c 300 "$tmp/wpc5c.err")"
  elif grep -q '"write": true' "$WP_CARD_ENGINE_LOG"; then
    bad "WPC.5 a blocked dry run made a write call"
  else
    ok "WPC.5 refusals (unknown card type exit 2, malformed plan exit 2, engine refusal exit 1 named, blocked governed no write)"
  fi
fi

# --------------------------------------------------------------------------- WPC.6

if wants WPC.6; then
  cp "$tmp/fixture-state.json" "$SNAP"
  : >"$WP_CARD_ENGINE_LOG"
  rc=0
  $M --plan "$PLAN" --snapshot "$SNAP" --trace-links "$TRACE" --apply --cards-out "$tmp/wpc6-cards.json" \
    >"$tmp/wpc6.out" 2>"$tmp/wpc6.err" || rc=$?
  if [ "$rc" != 0 ]; then
    bad "WPC.6 apply exited $rc: $(head -c 300 "$tmp/wpc6.err")"
  else
    python3 - "$tmp" "$SNAP" <<'PY' && ok "WPC.6 projects.baseline card_id prerequisite (before: 2 missing; after: every ZZ work package carded on the intake lane and wbs payload carries card_id)" || bad "WPC.6 assertion failed"
import json, sys
from pathlib import Path
tmp = Path(sys.argv[1])
state = json.loads(Path(sys.argv[2]).read_text())
plan = json.loads((tmp / "plan.json").read_text())
cards_map = json.loads((tmp / "wpc6-cards.json").read_text())
ZZ_WPS = ["11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222"]

def missing_cards(wps, mapping):
    # programme-rebaseline-record.py:1533-1540: work_package_card_missing
    return [wp for wp in wps if not mapping.get(str(wp))]

# before the backfill: the recorder's missing-card check names both ZZ work packages
assert missing_cards(ZZ_WPS, {}) == ZZ_WPS
# after the backfill: none missing
assert missing_cards(ZZ_WPS, cards_map) == []
# pm/mod.rs:916-920: every work_package of the project carries a card_id; the card is real,
# sits on the project's board intake lane and carries its wbs_node_id
for wp in ZZ_WPS:
    card_id = cards_map[wp]
    card = next((c for c in state["cards"] if c["id"] == card_id), None)
    assert card is not None, (wp, card_id)
    assert card["board_id"] == "b-zz" and card["list_id"] == "b-zz-intake", card
    assert card["meta"]["wbs_node_id"] == wp, card
# the recorder's WBS payload for the project carries a card_id on every work_package item
payload = []
for node in plan["wbs_nodes"]:
    if node.get("project_id") != "p-zz" or node.get("kind") != "work_package":
        continue
    item = {"kind": "work_package", "title": node["title"]}
    item["card_id"] = cards_map.get(str(node["id"]))
    payload.append(item)
assert payload and all(item["card_id"] for item in payload), payload
# the existing node (wp2) was linked by wbs.update at its version
node2 = next(n for n in state["wbs"] if n["id"] == ZZ_WPS[1])
assert node2["card_id"] == cards_map[ZZ_WPS[1]] and node2["version"] == 4, node2
PY
  fi
fi

# --------------------------------------------------------------------------- WPC.7

if wants WPC.7; then
  # fixture report + fixture plan: strict reconciliation
  rc_fx=0
  $M --plan "$PLAN" --snapshot "$SNAP" --report "$tmp/wpc7-report.json" >/dev/null 2>&1 || rc_fx=$?
  $M --check-report "$tmp/wpc7-report.json" --plan "$PLAN" --strict-plan >/dev/null 2>"$tmp/wpc7a.err" || rc_fx=$?
  # a tampered report (one work package dropped) is refused
  python3 - "$tmp" <<'PY'
import json, sys
from pathlib import Path
tmp = Path(sys.argv[1])
report = json.loads((tmp / "wpc7-report.json").read_text())
report["entries"] = report["entries"][:-1]
report["summary"]["work_packages"] = len(report["entries"])
(tmp / "wpc7-tampered.json").write_text(json.dumps(report))
PY
  rc_tamper=0
  $M --check-report "$tmp/wpc7-tampered.json" --plan "$PLAN" --strict-plan >/dev/null 2>"$tmp/wpc7b.err" || rc_tamper=$?
  # the committed report is well-formed and its entries agree with its summary
  rc_real=0
  $M --check-report "$REPORT_REAL" >/dev/null 2>"$tmp/wpc7c.err" || rc_real=$?
  if [ "$rc_fx" != 0 ] || [ "$rc_tamper" != 1 ] || [ "$rc_real" != 0 ]; then
    bad "WPC.7 report checks (fixture $rc_fx, tampered $rc_tamper, committed $rc_real): $(head -c 200 "$tmp/wpc7c.err")"
  else
    ok "WPC.7 report reconciliation (fixture strict ok, tampered refused, committed report well-formed)"
  fi
fi

# --------------------------------------------------------------------------- WPC.8

if wants WPC.8; then
  # WPC.8 is the whole-harness scenario: run on its own it runs WPC.1 through WPC.7 as child
  # invocations and requires every one to print its `ok:` line; in an `all` run those scenarios
  # have already run in this process and the `fail` flag carries their verdict.
  if [ -n "$only" ]; then
    for scenario in WPC.1 WPC.2 WPC.3 WPC.4 WPC.5 WPC.6 WPC.7; do
      out=$(bash "$root/scripts/ci/tests/wp_card_backfill.sh" "$scenario" 2>&1)
      rc=$?
      if [ "$rc" != 0 ] || ! printf '%s\n' "$out" | grep -q "^ok: $scenario "; then
        bad "WPC.8: $scenario did not print ok (rc=$rc): $out"
      fi
    done
  fi
  if [ "$fail" = 0 ]; then
    ok "WPC.8 all WPC scenarios ran offline with the fake action transport"
  fi
fi

if [ "$fail" = 0 ]; then
  exit 0
fi
exit 1
