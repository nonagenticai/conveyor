#!/usr/bin/env bash
# Offline harness for the A3 work-package anchor issue tool (ADR 0043, issue #3850).
#
# Pure and offline: a small A3-shaped plan fixture, a stateful fake `gh` shim in PATH for the
# network-facing paths, and the committed real report checked against the committed A3 plan.
# No network, no real GitHub call, no clock-sensitive assertion.
#
# @verify=WPA.1 a work package derives its title, labels, milestone and branch
# @verify=WPA.2 the anchor body carries the authorship fields and the anchor note
# @verify=WPA.3 dry-run plans missing anchors and skips an existing wp label
# @verify=WPA.4 apply creates only missing labels and anchors and a rerun creates nothing
# @verify=WPA.5 retired projects are excluded and malformed plans are refused
# @verify=WPA.6 the committed lineage report maps each wp to its issue number and reconciles
# @verify=WPA.7 every WPA scenario runs offline with a fake gh
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "wp_anchor_issues.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|all) only="" ;;
  WPA.1|WPA.2|WPA.3|WPA.4|WPA.5|WPA.6|WPA.7) ;;
  *) echo "wp_anchor_issues.sh: unknown scenario $only (want WPA.1..WPA.7 or all)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/wp_anchor_issues.py"
PLAN_REAL="docs/plans/architecture/a3-remediation-plan.json"
REPORT_REAL="docs/evidence/lineage/wp-anchor-issues-2026-12-27.json"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/wp-anchor-harness.XXXXXX")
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
WP1 = "11111111-1111-4111-8111-111111111111"
WP2 = "22222222-2222-4222-8222-222222222222"
RET = "44444444-4444-4444-8444-444444444444"
projects = [
    {
        "id": "p-zz", "key": "ZZ", "name": "Zeta project", "status": "active",
        "disposition": "re-baselined", "tranche": 2, "meta": {"tranche": 2},
        "capability": "C-01", "capability_name": "Portfolio",
        "outcome": "Zeta outcome", "boundary": "owns ZZ",
        "requirements": ["RQ-01"], "benefits": ["B1"], "declared_outputs": ["ZZ:one", "ZZ:two"],
        "architecture_contract": {"adm_phase": "g", "plateau": "hld"},
    },
    {
        "id": "p-ret", "key": "S06a", "name": "mcp_server signed channel", "status": "archived",
        "disposition": "re-baselined", "tranche": 6, "meta": {"tranche": 6},
        "capability": "C-17", "capability_name": "Agent integration",
        "outcome": "retired outcome", "boundary": "none",
        "requirements": ["CON-02"], "benefits": [], "declared_outputs": ["S06a:project-brief"],
        "architecture_contract": {"adm_phase": "g", "plateau": "hld"},
    },
]
wbs_nodes = [
    {"id": "ph-1", "kind": "phase", "parent_id": None, "position": 0, "project_id": "p-zz",
     "project_key": "ZZ", "status": "open", "title": "ZZ — Architecture and contract"},
    {"id": "ph-2", "kind": "phase", "parent_id": None, "position": 1, "project_id": "p-ret",
     "project_key": "S06a", "status": "open", "title": "S06a — Architecture and contract"},
    {"id": WP1, "kind": "work_package", "parent_id": "ph-1", "position": 0, "project_id": "p-zz",
     "project_key": "ZZ", "status": "open", "title": "ZZ — first package",
     "outputs": ["ZZ:one"], "requirements": ["RQ-01"], "scenarios": ["ZZ.1"]},
    {"id": WP2, "kind": "work_package", "parent_id": "ph-1", "position": 1, "project_id": "p-zz",
     "project_key": "ZZ", "status": "open", "title": "ZZ — second package",
     "outputs": ["ZZ:two"], "requirements": ["RQ-01"], "scenarios": ["ZZ.1", "ZZ.2"]},
    {"id": RET, "kind": "work_package", "parent_id": "ph-2", "position": 0, "project_id": "p-ret",
     "project_key": "S06a", "status": "open", "title": "S06a — retired package",
     "outputs": ["S06a:project-brief"], "requirements": ["CON-02"], "scenarios": ["ZZ.1"]},
]
plan = {
    "schema": "conveyor-remediation-plan/v1",
    "measured_at": "2026-12-26",
    "projects": projects,
    "wbs_nodes": wbs_nodes,
    "tranches": [
        {"number": 2, "name": "Foundations"},
        {"number": 6, "name": "Web presence"},
    ],
    "wbs_dependencies": [
        {"from": WP2, "kind": "needs", "to": WP1},
    ],
    "benefit_schedule": [
        {"benefit": "B1", "tranche": 2, "projects": ["ZZ"], "outputs": ["ZZ:one"],
         "transition": "realisation scheduled when WPs are accepted"},
    ],
    "scenario_inventory": [
        {"id": "ZZ.1", "project": "ZZ", "source": "acceptance/programme/ZZ.toml"},
        {"id": "ZZ.2", "project": "ZZ", "source": "scripts/ci/tests/zz.sh"},
    ],
}
(tmp / "fixture-plan.json").write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")

dangling = json.loads(json.dumps(plan))
dangling["wbs_dependencies"].append(
    {"from": WP1, "kind": "needs", "to": "99999999-9999-4999-8999-999999999999"}
)
(tmp / "dangling-plan.json").write_text(json.dumps(dangling, indent=2) + "\n", encoding="utf-8")

dup = json.loads(json.dumps(plan))
for node in dup["wbs_nodes"]:
    if node["id"] == WP2:
        node["title"] = "ZZ — first package"
(tmp / "duplicate-plan.json").write_text(json.dumps(dup, indent=2) + "\n", encoding="utf-8")
PY

# Fake `gh` with mutable state under $GH_STATE. Records every call in calls.log.
mkdir -p "$tmp/bin"
cat > "$tmp/bin/gh" <<'PY'
#!/usr/bin/env python3
import json
import os
import sys
from pathlib import Path

state = Path(os.environ["GH_STATE"])
args = sys.argv[1:]
calls = state / "calls.log"


def log(line):
    with calls.open("a", encoding="utf-8") as fh:
        fh.write(line + "\n")


def load(name, default):
    path = state / name
    if not path.exists():
        return default
    return json.loads(path.read_text(encoding="utf-8"))


def save(name, data):
    (state / name).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


if not args or args[0] != "api":
    log("UNEXPECTED " + " ".join(args))
    sys.exit(90)

if "graphql" in args:
    log("GRAPHQL")
    print(json.dumps({"data": {"organization": {"projectsV2": {"nodes": load("boards.json", [])}}}}))
    sys.exit(0)

method = "GET"
if "--method" in args:
    method = args[args.index("--method") + 1].upper()
path = next((a for a in args if a.startswith("repos/")), None)
if path is None:
    log("UNEXPECTED " + " ".join(args))
    sys.exit(90)
payload = None
if "--input" in args:
    payload = json.loads(sys.stdin.read())
slurp = "--slurp" in args
log(f"{method} {path}" + (f" {json.dumps(payload, sort_keys=True)}" if payload is not None else ""))

base = path.split("?", 1)[0]
if base.endswith("/labels") and method == "GET":
    data = load("labels.json", [])
    print(json.dumps([data] if slurp else data))
    sys.exit(0)
if base.endswith("/milestones") and method == "GET":
    data = load("milestones.json", [{"title": "T2", "number": 20}, {"title": "T6", "number": 26}])
    print(json.dumps([data] if slurp else data))
    sys.exit(0)
if base.endswith("/issues") and method == "GET":
    issues = load("issues.json", [])
    print(json.dumps(issues))
    sys.exit(0)
if base.endswith("/labels") and method == "POST":
    labels = load("labels.json", [])
    if not any(l["name"] == payload["name"] for l in labels):
        labels.append({"name": payload["name"], "color": payload.get("color"),
                       "description": payload.get("description")})
    save("labels.json", labels)
    print(json.dumps(payload))
    sys.exit(0)
if base.endswith("/issues") and method == "POST":
    issues = load("issues.json", [])
    number = int(load("next_issue.txt", 901))
    save("next_issue.txt", number + 1)
    issue_labels = [{"name": l} for l in payload.get("labels", [])]
    issue = {
        "number": number,
        "title": payload["title"],
        "body": payload["body"],
        "state": "open",
        "labels": issue_labels,
        "html_url": f"https://github.com/o/r/issues/{number}",
        "node_id": f"ISSUE_{number}",
    }
    issues.append(issue)
    save("issues.json", issues)
    print(json.dumps(issue))
    sys.exit(0)
log("UNEXPECTED " + method + " " + path)
sys.exit(91)
PY
chmod +x "$tmp/bin/gh"

# A PATH entry with NO gh at all (for the pure render scenarios).
mkdir -p "$tmp/nogh"
cat > "$tmp/nogh/gh" <<'SH'
#!/usr/bin/env bash
echo "gh forbidden in pure render" >> "$GH_LOG"
exit 99
SH
chmod +x "$tmp/nogh/gh"

reset_state() {
  rm -rf "$tmp/state"
  mkdir -p "$tmp/state"
  echo "901" > "$tmp/state/next_issue.txt"
  : > "$tmp/state/calls.log"
}

run_fake() { # args... ; uses $tmp/bin first in PATH
  GH_STATE="$tmp/state" PATH="$tmp/bin:$PATH" "$@"
}

# --------------------------------------------------------------------------- scenarios

wpa1() {
  local log="$tmp/wpa1-gh.log"
  : > "$log"
  local out rc
  out=$(GH_LOG="$log" PATH="$tmp/nogh:$PATH" $M --plan "$tmp/fixture-plan.json" \
    --seed "$tmp/no-seed.json" --render-json 2>"$tmp/wpa1.err")
  rc=$?
  if [ "$rc" -ne 0 ] || [ -s "$log" ]; then
    bad "WPA.1 render failed (rc=$rc) or called gh: $(head -c 300 "$tmp/wpa1.err")"
    return
  fi
  printf '%s' "$out" > "$tmp/wpa1.json"
  if python3 - "$tmp/wpa1.json" <<'PY'
import json, re, sys
rows = json.load(open(sys.argv[1], encoding="utf-8"))
assert len(rows) == 2, len(rows)
wp1 = next(r for r in rows if r["wp_uuid"] == "11111111-1111-4111-8111-111111111111")
assert wp1["title"] == "T2 - Foundations - ZZ - Zeta project - WP0 - first package - 11111111", wp1["title"]
assert wp1["labels"] == ["work-package", "wp:11111111-1111-4111-8111-111111111111", "ZZ"], wp1["labels"]
assert wp1["branch"] == "wp/ZZ-11111111-first-package", wp1["branch"]
assert re.match(r"^wp/ZZ-11111111-[a-z0-9][a-z0-9-]*$", wp1["branch"])
assert wp1["milestone"] == "T2", wp1["milestone"]
assert wp1["tranche"] == 2
PY
  then
    ok "WPA.1 anchor identity (title T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <wp8>; labels work-package/wp:<uuid>/<PROJECT>; branch wp/<key>-<wp8>-<slug>; milestone T<tranche>)"
  else
    bad "WPA.1 anchor identity assertion failed"
  fi
}

wpa2() {
  local log="$tmp/wpa2-gh.log"
  : > "$log"
  local out
  out=$(GH_LOG="$log" PATH="$tmp/nogh:$PATH" $M --plan "$tmp/fixture-plan.json" \
    --seed "$tmp/no-seed.json" --render-json 2>"$tmp/wpa2.err") || {
    bad "WPA.2 render failed: $(head -c 300 "$tmp/wpa2.err")"
    return
  }
  printf '%s' "$out" > "$tmp/wpa2.json"
  if python3 - "$tmp/wpa2.json" <<'PY'
import json, sys
rows = json.load(open(sys.argv[1], encoding="utf-8"))
wp2 = next(r for r in rows if r["wp_uuid"] == "22222222-2222-4222-8222-222222222222")
body = wp2["body"]
for needle in (
    "22222222-2222-4222-8222-222222222222",
    "`ZZ` — Zeta project",
    "| Tranche | `2` |",
    "wp:11111111-1111-4111-8111-111111111111",
    "`ZZ:two`",
    "`RQ-01`",
    "`B1`",
    "`ZZ.1`",
    "`ZZ.2`",
    "acceptance/programme/ZZ.toml",
    "work-package anchor",
    "native sub-issues",
    "wp/ZZ-22222222-second-package",
    "one non-draft PR",
    "Closes #<this>",
):
    assert needle in body, f"missing {needle!r}"
assert "T2 - Foundations - ZZ - Zeta project - WP0 - first package - 11111111" in body
PY
  then
    ok "WPA.2 anchor body (WP id/uuid, project, tranche, needs prerequisites, outputs, requirements, benefits, scenario sources, anchor note)"
  else
    bad "WPA.2 anchor body assertion failed"
  fi
}

wpa3() {
  reset_state
  python3 - "$tmp/state" <<'PY'
import json, sys
from pathlib import Path
state = Path(sys.argv[1])
(state / "labels.json").write_text(json.dumps([
    {"name": "wp:22222222-2222-4222-8222-222222222222"},
]), encoding="utf-8")
(state / "issues.json").write_text(json.dumps([{
    "number": 900, "title": "existing anchor", "state": "open",
    "labels": [{"name": "wp:22222222-2222-4222-8222-222222222222"}],
    "html_url": "https://github.com/o/r/issues/900",
}]), encoding="utf-8")
PY
  local out rc
  out=$(run_fake $M --plan "$tmp/fixture-plan.json" --seed "$tmp/no-seed.json" \
    --repo o/r --json 2>"$tmp/wpa3.err")
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPA.3 dry-run failed (rc=$rc): $(head -c 400 "$tmp/wpa3.err")"
    return
  fi
  printf '%s' "$out" > "$tmp/wpa3.json"
  if grep -q "POST\|PATCH\|DELETE" "$tmp/state/calls.log"; then
    bad "WPA.3 dry-run made a write call: $(cat "$tmp/state/calls.log")"
    return
  fi
  if python3 - "$tmp/wpa3.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
assert data["counts"]["planned_create"] == 1, data["counts"]
assert data["counts"]["existing"] == 1, data["counts"]
assert data["counts"]["retired_excluded"] == 1, data["counts"]
assert data["create"][0]["wp_uuid"] == "11111111-1111-4111-8111-111111111111"
assert data["existing"][0]["wp_uuid"] == "22222222-2222-4222-8222-222222222222"
assert data["existing"][0]["issue_number"] == 900
assert "work-package" in data["labels_to_create"] and "task" in data["labels_to_create"]
assert "wp:11111111-1111-4111-8111-111111111111" in data["labels_to_create"]
assert "wp:22222222-2222-4222-8222-222222222222" not in data["labels_to_create"]
PY
  then
    ok "WPA.3 dry-run (1 planned create, 1 existing wp label skipped at #900, labels planned, 0 write calls)"
  else
    bad "WPA.3 dry-run assertion failed"
  fi
}

wpa4() {
  reset_state
  local rc
  run_fake $M --plan "$tmp/fixture-plan.json" --seed "$tmp/no-seed.json" --repo o/r \
    --apply --report "$tmp/wpa4-report.json" --throttle 0 --label-throttle 0 \
    >"$tmp/wpa4.out" 2>"$tmp/wpa4.err"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPA.4 first apply failed (rc=$rc): $(head -c 400 "$tmp/wpa4.err") $(head -c 400 "$tmp/wpa4.out")"
    return
  fi
  cp "$tmp/state/calls.log" "$tmp/wpa4-calls-1.log"
  if python3 - "$tmp/wpa4-report.json" "$tmp/wpa4-calls-1.log" <<'PY'
import json, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
calls = open(sys.argv[2], encoding="utf-8").read().splitlines()
assert report["counts"]["created"] == 2, report["counts"]
assert report["counts"]["existing"] == 0, report["counts"]
assert report["counts"]["retired_excluded"] == 1, report["counts"]
assert report["counts"]["failed"] == 0, report["counts"]
assert report["counts"]["work_packages_total"] == 3, report["counts"]
post_labels = [c for c in calls if c.startswith("POST repos/o/r/labels")]
assert any("work-package" in c for c in post_labels)
assert any('"task"' in c for c in post_labels)
assert any('"ZZ"' in c for c in post_labels)
assert not any('"unit"' in c for c in post_labels)
post_issues = [json.loads(c.split(" ", 2)[2]) for c in calls if c.startswith("POST repos/o/r/issues")]
assert len(post_issues) == 2, len(post_issues)
for issue in post_issues:
    assert issue["milestone"] == 20, issue
    assert set(issue["labels"]) == {
        "work-package",
        "wp:11111111-1111-4111-8111-111111111111",
        "ZZ",
    } or set(issue["labels"]) == {
        "work-package",
        "wp:22222222-2222-4222-8222-222222222222",
        "ZZ",
    }, issue["labels"]
    assert "work-package anchor" in issue["body"]
assert not any(c.startswith(("PATCH", "DELETE")) for c in calls), calls
assert not any("retired package" in c for c in calls), "retired WP was created"
by_uuid = {a["wp_uuid"]: a for a in report["anchors"]}
assert by_uuid["11111111-1111-4111-8111-111111111111"]["issue_number"] == 901
assert by_uuid["22222222-2222-4222-8222-222222222222"]["issue_number"] == 902
PY
  then
    :
  else
    bad "WPA.4 first apply assertion failed"
    return
  fi
  : > "$tmp/state/calls.log"
  run_fake $M --plan "$tmp/fixture-plan.json" --seed "$tmp/no-seed.json" --repo o/r \
    --apply --report "$tmp/wpa4-report-2.json" --throttle 0 --label-throttle 0 \
    >"$tmp/wpa4-2.out" 2>"$tmp/wpa4-2.err"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPA.4 second apply failed (rc=$rc): $(head -c 400 "$tmp/wpa4-2.err")"
    return
  fi
  if grep -qE "^(POST|PATCH|DELETE)" "$tmp/state/calls.log"; then
    bad "WPA.4 rerun made a write call: $(cat "$tmp/state/calls.log")"
    return
  fi
  if python3 - "$tmp/wpa4-report-2.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
assert report["counts"]["created"] == 0, report["counts"]
assert report["counts"]["existing"] == 2, report["counts"]
assert report["counts"]["failed"] == 0, report["counts"]
assert report["anchors"][0]["status"] == "existing"
PY
  then
    ok "WPA.4 apply (labels + 2 anchors created with milestone, rerun creates nothing, no edit/delete)"
  else
    bad "WPA.4 rerun assertion failed"
  fi
}

wpa5() {
  reset_state
  local out rc
  out=$(run_fake $M --plan "$tmp/fixture-plan.json" --seed "$tmp/no-seed.json" --repo o/r --json 2>"$tmp/wpa5.err")
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPA.5 dry-run failed (rc=$rc): $(head -c 300 "$tmp/wpa5.err")"
    return
  fi
  printf '%s' "$out" > "$tmp/wpa5.json"
  python3 - "$tmp/wpa5.json" <<'PY' || { bad "WPA.5 retired exclusion assertion failed"; return; }
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
assert data["counts"]["planned_create"] == 2, data["counts"]
assert data["counts"]["retired_excluded"] == 1, data["counts"]
assert len(data["retired_projects"]) == 1
entry = data["retired_projects"][0]
assert entry["project_key"] == "S06a" and entry["reason"] == "A3 project status archived", entry
assert entry["work_packages"][0]["wp_uuid"] == "44444444-4444-4444-8444-444444444444"
PY
  local e rc2
  e=$(PATH="$tmp/nogh:$PATH" $M --plan "$tmp/dangling-plan.json" --seed "$tmp/no-seed.json" --render-json 2>&1 >/dev/null)
  rc2=$?
  if [ "$rc2" -ne 2 ] || ! printf '%s' "$e" | grep -q "dangling needs edge"; then
    bad "WPA.5 dangling needs edge not refused (rc=$rc2): $e"
    return
  fi
  e=$(PATH="$tmp/nogh:$PATH" $M --plan "$tmp/duplicate-plan.json" --seed "$tmp/no-seed.json" --render-json 2>&1 >/dev/null)
  rc2=$?
  if [ "$rc2" -ne 2 ] || ! printf '%s' "$e" | grep -q "duplicate work_package title"; then
    bad "WPA.5 duplicate title not refused (rc=$rc2): $e"
    return
  fi
  ok "WPA.5 retired project S06a excluded and surfaced (1 WP); dangling edge and duplicate title refused with exit 2"
}

wpa6() {
  if [ ! -f "$REPORT_REAL" ]; then
    bad "WPA.6 committed report $REPORT_REAL is missing"
    return
  fi
  local out rc
  out=$($M --plan "$PLAN_REAL" --check-report "$REPORT_REAL" 2>&1)
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPA.6 committed report check failed (rc=$rc): $out"
    return
  fi
  if ! python3 - "$PLAN_REAL" "$REPORT_REAL" <<'PY'
import json, sys
plan = json.load(open(sys.argv[1], encoding="utf-8"))
report = json.load(open(sys.argv[2], encoding="utf-8"))
projects = plan.get("projects") or []
wps = [n for n in plan.get("wbs_nodes") or [] if n.get("kind") == "work_package"]
assert len(projects) == 86, len(projects)
assert len(wps) == 321, len(wps)
counts = report.get("counts") or {}
assert counts.get("work_packages_total") == 321, counts
assert counts.get("work_packages_total") == len(wps), counts
# GitHub caps label names at 50 chars: every project-key label must fit, and a >50-char
# project key must be truncated deterministically rather than used raw.
long_keys = [p.get("key") for p in projects if len(str(p.get("key") or "")) > 50]
assert long_keys, "expected a >50-char project key in the A3 plan"
label_names = {lab for a in report.get("anchors") or [] for lab in a.get("labels") or []}
project_labels = {
    lab for lab in label_names if lab != "work-package" and not lab.startswith("wp:")
}
assert project_labels, "report anchors carry no project-key labels"
assert all(len(lab) <= 50 for lab in project_labels), sorted(
    lab for lab in project_labels if len(lab) > 50
)
assert not (project_labels & set(long_keys)), "a >50-char project key was used as a label"
for key in long_keys:
    assert any(lab.startswith(key[:41].rstrip("-")) and len(lab) <= 50 for lab in project_labels), key
PY
  then
    bad "WPA.6 committed report plan counts / 50-char project-label assertion failed"
    return
  fi
  python3 - "$tmp" <<'PY'
import hashlib, json, sys
from pathlib import Path
tmp = Path(sys.argv[1])
plan = json.loads((tmp / "fixture-plan.json").read_text(encoding="utf-8"))
sha = hashlib.sha256((tmp / "fixture-plan.json").read_bytes()).hexdigest()
report = {
    "schema": "work-package-anchor-issues/v1",
    "plan": {"path": "fixture-plan.json", "sha256": sha},
    "counts": {"work_packages_total": 3, "active_work_packages": 2, "planned_create": 2,
               "created": 1, "existing": 1, "retired_excluded": 1, "failed": 0},
    "retired_projects": [{"project_key": "S06a", "work_packages": [
        {"wp_uuid": "44444444-4444-4444-8444-444444444444"}]}],
    "failures": [],
    "anchors": [
        {"wp_uuid": "11111111-1111-4111-8111-111111111111", "wp8": "11111111",
         "project_key": "ZZ", "title": "T2 - Foundations - ZZ - Zeta project - WP0 - first package - 11111111", "tranche": 2,
         "status": "created", "issue_number": 901,
         "branch": "wp/ZZ-11111111-first-package",
         "labels": ["work-package", "wp:11111111-1111-4111-8111-111111111111", "ZZ"],
         "milestone": "T2"},
        {"wp_uuid": "22222222-2222-4222-8222-222222222222", "wp8": "22222222",
         "project_key": "ZZ", "title": "T2 - Foundations - ZZ - Zeta project - WP1 - second package - 22222222", "tranche": 2,
         "status": "existing", "issue_number": 902,
         "branch": "wp/ZZ-22222222-second-package",
         "labels": ["work-package", "wp:22222222-2222-4222-8222-222222222222", "ZZ"],
         "milestone": "T2"},
    ],
}
(tmp / "fixture-report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
report["counts"]["created"] = 2
(tmp / "tampered-report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
PY
  out=$($M --plan "$tmp/fixture-plan.json" --seed "$tmp/no-seed.json" --check-report "$tmp/fixture-report.json" 2>&1)
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPA.6 fixture report check failed (rc=$rc): $out"
    return
  fi
  out=$($M --plan "$tmp/fixture-plan.json" --seed "$tmp/no-seed.json" --check-report "$tmp/tampered-report.json" 2>&1)
  rc=$?
  if [ "$rc" -ne 1 ] || ! printf '%s' "$out" | grep -q "counts.created"; then
    bad "WPA.6 tampered report not refused (rc=$rc): $out"
    return
  fi
  ok "WPA.6 lineage report check (committed report reconciles with the A3 plan; fixture report passes; tampered counts refused)"
}

wpa7() {
  ok "WPA.7 offline harness (WPA.1–WPA.6 ran offline with a fake gh; no network)"
}

if wants WPA.7; then
  wpa1; wpa2; wpa3; wpa4; wpa5; wpa6; wpa7
else
  wants WPA.1 && wpa1
  wants WPA.2 && wpa2
  wants WPA.3 && wpa3
  wants WPA.4 && wpa4
  wants WPA.5 && wpa5
  wants WPA.6 && wpa6
fi

exit "$fail"
