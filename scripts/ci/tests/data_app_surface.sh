#!/usr/bin/env bash
# conveyor#2796 — the C2 Data governance application-surface harness.
#
# One scenario per acceptance id (the Playwright spec carries the tagged tests for the
# destination scenarios; this harness binds the served-surface and architecture-record ones):
#   DATA-APP.1  the data read operations are served data.* operations and the app adds
#               no private /api/data/ endpoint
#   DATA-APP.2  the destination and its Playwright spec carry the four views, the
#               empty/error/happy/refusal states and the spec's tagged scenarios
#   DATA-APP.3  a refusal is shown with the server's code and sentence, never a fixture
#   DATA-APP.4  the UI map row, the spec tags and the architecture artefact links exist
#   DATA-APP.5  the C2 typed architecture record passes model-artefacts --check
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/data_app_surface.sh
# Exits non-zero when any scenario fails. The harness reads committed files and runs the
# offline model-artefacts check for DATA-APP.5; no network, no clock, no database.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }
verdict() { if [ "$3" -eq 0 ]; then ok "$1" "$2"; else no "$1" "$2"; fi; }

SCREEN="apps/web/src/screens/data_governance.rs"
SPEC="apps/web/e2e/data-governance.spec.ts"

# @verify=DATA-APP.1
check_app1() {
  test -f served-spec.lock.json || { echo "served-spec.lock.json is absent"; return 1; }
  test -f docs/design/data/actions.json || { echo "docs/design/data/actions.json is absent"; return 1; }
  python3 -I - <<'PY'
import json
import pathlib
import sys

actions = set(json.loads(pathlib.Path("docs/design/data/actions.json").read_text())["actions"])
lock = json.loads(pathlib.Path("served-spec.lock.json").read_text())["operations"]

# The read operations of the three served C2 dependency units (#2781 catalogue/glossary,
# #2783 lineage, #2784 master/crosswalk). #2782 governance reads are checked once declared in
# the action source below.
required = [
    "data.catalog_list",
    "data.catalog_get",
    "data.glossary_list",
    "data.glossary_get",
    "data.lineage_query",
    "data.master_list",
    "data.crosswalk_get",
]
missing_actions = [name for name in required if name not in actions]
missing_lock = [
    name for name in required
    if f"POST /api/actions/{name}/invocations" not in lock
]
if missing_actions:
    print("actions.json lacks the data read operations:", ", ".join(missing_actions))
if missing_lock:
    print("served-spec.lock.json lacks the data read operations:", ", ".join(missing_lock))
if missing_actions or missing_lock:
    sys.exit(1)

# Every data.* action in the mirror is a served operation.
mirror = sorted(name for name in actions if name.startswith("data."))
broken = [name for name in mirror if f"POST /api/actions/{name}/invocations" not in lock]
if broken:
    print("data.* actions in actions.json but not in served-spec.lock.json:", ", ".join(broken))
    sys.exit(1)

# Once the governance unit (#2782) declares its read operations in the action source, they
# must be in both mirrors.
source = "\n".join(
    path.read_text(encoding="utf-8")
    for path in sorted(pathlib.Path("crates/actions/src").rglob("*.rs"))
)
governance = [
    "data.ownership_list",
    "data.classification_list",
    "data.retention_list",
    "data.quality_rule_list",
    "data.quality_rule_measure",
    "data.incident_list",
]
for name in governance:
    if f'"{name}"' not in source:
        continue
    if name not in actions:
        print(f"governance action {name} is declared in the source but absent from actions.json")
        sys.exit(1)
    if f"POST /api/actions/{name}/invocations" not in lock:
        print(f"governance action {name} is declared in the source but absent from served-spec.lock.json")
        sys.exit(1)

# The app adds no private data endpoint; every read is the served invocation route.
hits = []
web_root = pathlib.Path("apps/web/src")
for path in sorted(web_root.rglob("*")):
    if path.is_file() and path.suffix in {".rs", ".js", ".ts", ".html"}:
        if "/api/data/" in path.read_text(encoding="utf-8", errors="ignore"):
            hits.append(path.as_posix())
if hits:
    print("apps/web/src carries a private /api/data/ endpoint:", ", ".join(hits))
    sys.exit(1)
PY
}
if check_app1 >/tmp/data-app1-$$.log 2>&1; then verdict DATA-APP.1 "the data reads are served data.* operations and the app adds no private endpoint" 0; else cat /tmp/data-app1-$$.log; verdict DATA-APP.1 "the data reads are served data.* operations and the app adds no private endpoint" 1; fi
rm -f /tmp/data-app1-$$.log

# DATA-APP.2 — destination and BDD spec shape (§P2)
check_app2() {
  test -f "$SCREEN" || { echo "$SCREEN is absent"; return 1; }
  test -f "$SPEC" || { echo "$SPEC is absent"; return 1; }
  python3 -I - "$SCREEN" "$SPEC" <<'PY'
import pathlib
import re
import sys

screen_path, spec_path = sys.argv[1], sys.argv[2]
screen = pathlib.Path(screen_path).read_text(encoding="utf-8")
spec = pathlib.Path(spec_path).read_text(encoding="utf-8")
app_rs = pathlib.Path("apps/web/src/app.rs").read_text(encoding="utf-8")
status_rs = pathlib.Path("apps/web/src/status.rs").read_text(encoding="utf-8")
mod_rs = pathlib.Path("apps/web/src/screens/mod.rs").read_text(encoding="utf-8")
four_state = pathlib.Path("scripts/ci/tests/web_four_state.sh").read_text(encoding="utf-8")

problems = []


def need(condition, message):
    if not condition:
        problems.append(message)


# Route, module, breadcrumb and sidebar gate.
need(
    re.search(r'<Route\s+path=path!\("/data"\)\s+view=DataGovernanceScreen\s*/>', app_rs) is not None,
    "app.rs does not route /data to DataGovernanceScreen",
)
need('("/data", "Data governance")' in app_rs, "app.rs destination_label lacks /data → Data governance")
need("pub mod data_governance;" in mod_rs, "screens/mod.rs lacks pub mod data_governance")
need(
    '"Data governance"' in status_rs and '"/data"' in status_rs,
    "status.rs NAV lacks the Data governance destination",
)
need(
    re.search(
        r'Gate::Any\(&\s*\[\s*"data\.catalog_list"\s*,\s*"data\.lineage_query"\s*,\s*"data\.master_list"\s*,?\s*\]\)',
        status_rs,
    )
    is not None,
    "status.rs NAV lacks the manifest gate on the data reads",
)

# Four views, all five test ids, the real action names and the three states/components.
for testid in (
    "data-governance",
    "data-catalogue",
    "data-governance-view",
    "data-lineage",
    "data-master-data",
):
    need(f'data-testid="{testid}"' in screen, f"screen lacks data-testid={testid}")
for view in ("Catalogue", "Governance", "Lineage", "Master data"):
    need(f'"{view}"' in screen, f"screen lacks the {view} tab label")
for action in (
    "data.catalog_list",
    "data.catalog_get",
    "data.glossary_list",
    "data.lineage_query",
    "data.master_list",
    "data.crosswalk_get",
    "data.ownership_list",
    "data.classification_list",
    "data.retention_list",
    "data.quality_rule_list",
    "data.quality_rule_measure",
    "data.incident_list",
):
    need(action in screen, f"screen never names {action}")
need("has_action(" in screen, "screen does not gate reads on ctx.has_action")
# Each governance read is invoked, not merely named: the list reads come from
# GOVERNANCE_SECTIONS through ctx.has_action(action) + client.invoke(action, ...), and the
# read-time quality measure is invoked by its own literal call inside load_governance.
sections = re.search(r"const GOVERNANCE_SECTIONS:[^=]*=\s*\[(.*?)\];", screen, re.S)
need(sections is not None, "screen lacks the GOVERNANCE_SECTIONS read table")
if sections is not None:
    listed = set(re.findall(r'\(\s*"[^"]+",\s*"(data\.[a-z_]+)",\s*"[^"]*",', sections.group(1)))
    for action in (
        "data.ownership_list",
        "data.classification_list",
        "data.retention_list",
        "data.quality_rule_list",
        "data.incident_list",
    ):
        need(action in listed, f"GOVERNANCE_SECTIONS never lists {action}")
need(
    re.search(r"for\s*\([^)]*\)\s+in\s+GOVERNANCE_SECTIONS", screen) is not None,
    "load_governance never loops over GOVERNANCE_SECTIONS",
)
need(
    re.search(r"has_action\(action\)", screen) is not None
    and re.search(r"\.invoke\(\s*action\s*,", screen) is not None,
    "governance list reads are not invoked through ctx.has_action(action) and client.invoke(action, ...)",
)
need(
    re.search(r'\.invoke\(\s*"data\.quality_rule_measure"\s*,', screen) is not None,
    "screen never invokes data.quality_rule_measure",
)
need(
    re.search(r'has_action\(\s*"data\.quality_rule_measure"\s*\)', screen) is not None,
    "data.quality_rule_measure is not gated on ctx.has_action",
)
need("ErrorPanel" in screen, "screen does not render ErrorPanel")
need("Empty" in screen, "screen does not render Empty")
need("Planned" in screen, "screen does not render Planned")
need(".invoke(" in screen or "read_rows(" in screen, "screen does not invoke a registry action")
need("Loading" in screen or "Reading the" in screen, "screen has no loading state")
need("/api/data/" not in screen, "screen names a private /api/data/ endpoint")
if re.search(r"^[ \t]*(pub[ \t]+)?(const|static)[ \t]+[A-Z0-9_]*FIXTURE|data-fixture=|include_(str|bytes)!\([ \t]*\"[^\"]*fixtures?/", screen, re.M):
    problems.append("screen renders a static fixture")

# The Playwright spec: four-state markers, the @verify tags, the route literal and the stubs.
for state in ("empty", "error", "happy", "refusal"):
    need(f"[four-state][{state}]" in spec, f"e2e spec is missing the [four-state][{state}] test")
for tag in ("DATA-APP.2", "DATA-APP.3", "DATA-APP.4"):
    count = spec.count(f"@verify={tag}")
    need(count == 1, f"e2e spec carries @verify={tag} {count} time(s), expected exactly 1")
need('page.goto("/data")' in spec, 'e2e spec lacks the literal page.goto("/data")')
for testid in (
    "data-governance",
    "data-catalogue",
    "data-governance-view",
    "data-lineage",
    "data-master-data",
):
    need(testid in spec, f"e2e spec never asserts {testid}")
for action in (
    "data.catalog_list",
    "data.glossary_list",
    "data.lineage_query",
    "data.master_list",
    "data.crosswalk_get",
):
    need(action in spec, f"e2e spec never stubs or reads {action}")
need("application/problem+json" in spec, "e2e spec does not answer with an RFC 9457 problem document")
need("forced by the spec" in spec, "e2e spec does not exercise the served error state")
need(".only(" not in spec, "e2e spec contains a .only test")
need(
    "apps/web/e2e/data-governance.spec.ts" in four_state,
    "web_four_state.sh DEFAULT_SPECS lacks apps/web/e2e/data-governance.spec.ts",
)

if problems:
    for problem in problems:
        print(problem)
    sys.exit(1)
PY
}
if check_app2 >/tmp/data-app2-$$.log 2>&1; then verdict DATA-APP.2 "the destination and its BDD spec carry the four views, states and tags" 0; else cat /tmp/data-app2-$$.log; verdict DATA-APP.2 "the destination and its BDD spec carry the four views, states and tags" 1; fi
rm -f /tmp/data-app2-$$.log

# DATA-APP.3 — honest refusal (§P2)
check_app3() {
  test -f "$SCREEN" || { echo "$SCREEN is absent"; return 1; }
  test -f "$SPEC" || { echo "$SPEC is absent"; return 1; }
  python3 -I - "$SCREEN" "$SPEC" <<'PY'
import pathlib
import sys

screen = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
spec = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
problems = []


def need(condition, message):
    if not condition:
        problems.append(message)


need('invoke_refusal("data.lineage_query"' in screen, "the lineage view does not keep the refusal problem document")
need("refusal_text" in screen, "the screen does not format a refusal with its status/code")
need('role="alert"' in screen and "data-lineage-refusal" in screen, "the lineage refusal has no p.notice[role=alert]")
need("result.set(None)" in screen and "refusal.set(Some" in screen, "the refusal path does not clear the prior result")
need("[four-state][refusal]" in spec, "the e2e spec has no refusal test")
app3_tag = "@verify=" + "DATA-APP.3"
need(app3_tag in spec, f"the e2e spec lacks {app3_tag}")
need("not_found" in spec, "the refusal test does not assert the server's named code")
need('data-lineage-result")' in spec and "toHaveCount(0)" in spec, "the refusal test does not assert no fixture result rows")
need("stubAction(page, \"data.lineage_query\", 404" in spec, "the refusal test does not stub a 404 lineage query")
if problems:
    for problem in problems:
        print(problem)
    sys.exit(1)
PY
  if [ $? -ne 0 ]; then return 1; fi
  bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/tmp/data-app3-nofix-$$.log 2>&1 || {
    cat /tmp/data-app3-nofix-$$.log
    rm -f /tmp/data-app3-nofix-$$.log
    return 1
  }
  rm -f /tmp/data-app3-nofix-$$.log
  return 0
}
if check_app3 >/tmp/data-app3-$$.log 2>&1; then verdict DATA-APP.3 "a refusal shows the server's code and sentence, never fixture rows" 0; else cat /tmp/data-app3-$$.log; verdict DATA-APP.3 "a refusal shows the server's code and sentence, never fixture rows" 1; fi
rm -f /tmp/data-app3-$$.log

# DATA-APP.4 — artefact relation (§P3)
check_app4() {
  test -f "$SCREEN" || { echo "$SCREEN is absent"; return 1; }
  test -f "$SPEC" || { echo "$SPEC is absent"; return 1; }
  python3 -I - "$SCREEN" "$SPEC" <<'PY'
import json
import pathlib
import re
import sys

screen = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
spec = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
ui_map = pathlib.Path("apps/web/src/screens/system_architecture.rs").read_text(encoding="utf-8")
arch_spec = pathlib.Path("apps/web/e2e/system-architecture.spec.ts").read_text(encoding="utf-8")
walk = pathlib.Path("scripts/build-walk-coverage.py").read_text(encoding="utf-8")
census = json.loads(pathlib.Path("docs/evidence/walk-census.json").read_text(encoding="utf-8"))
problems = []


def need(condition, message):
    if not condition:
        problems.append(message)


# The UI map lists the destination and the web spec asserts it.
need(
    re.search(r'UI_MAP:\s*\[\(&str,\s*&str,\s*&str\);\s*15\]', ui_map) is not None,
    "UI_MAP length is not 15",
)
need(
    re.search(r'\("Data governance",\s*"/data",\s*"data\.\*"\)', ui_map) is not None,
    'UI_MAP lacks ("Data governance", "/data", "data.*")',
)
need('"/data"' in arch_spec, "system-architecture.spec.ts does not assert /data")
need('"Data governance"' in arch_spec, "system-architecture.spec.ts does not assert Data governance")

# The screen links the ArchiMate catalogue, the derived UML model, the BPMN process and the
# four unit BDD scenario harnesses.
need('data-testid="data-artefacts"' in screen, "screen lacks the data-artefacts link panel")
for token in (
    "docs/design/architecture/data-entities.json",
    "docs/design/architecture/data-architecture.md",
    "docs/design/architecture/diagrams/bpmn-delivery.mmd",
    "ArchiMate",
    "UML",
    "BPMN",
):
    need(token in screen, f"screen does not link/name {token}")
for issue in ("#2781", "#2782", "#2783", "#2784"):
    need(issue in screen, f"screen does not link the unit BDD scenario {issue}")
for harness in (
    "data_metadata_management.sh",
    "data_governance.sh",
    "data_lineage.sh",
    "master_data.sh",
):
    need(harness in screen, f"screen does not name the BDD harness {harness}")

# The Playwright spec carries the artefact assertion and tag.
app4_tag = "@verify=" + "DATA-APP.4"
need(app4_tag in spec, f"the e2e spec lacks {app4_tag}")
need("data-artefacts" in spec, "e2e spec does not assert the artefact panel")
for token in ("data-entities.json", "data-architecture.md", "bpmn-delivery.mmd"):
    need(token in spec, f"e2e spec does not assert the artefact link {token}")

# The walk census maps /data to the governance room.
need(
    '"/data": ("governance", "T15", "e2e/procedures-governance/data-governance.spec.ts")' in walk,
    "build-walk-coverage.py ROUTES lacks /data in the governance room",
)
rows = {row.get("pattern"): row for row in census.get("routes", [])}
row = rows.get("/data")
need(row is not None, "walk-census.json has no /data route row")
if row is not None:
    need(row.get("room") == "governance", f"/data census room is {row.get('room')!r}, expected governance")
    need(row.get("view") == "DataGovernanceScreen", f"/data census view is {row.get('view')!r}")
    need(
        row.get("spec") == "e2e/procedures-governance/data-governance.spec.ts",
        f"/data census spec is {row.get('spec')!r}",
    )

if problems:
    for problem in problems:
        print(problem)
    sys.exit(1)
PY
}
if check_app4 >/tmp/data-app4-$$.log 2>&1; then verdict DATA-APP.4 "the UI map, BDD tags and architecture artefact links are present" 0; else cat /tmp/data-app4-$$.log; verdict DATA-APP.4 "the UI map, BDD tags and architecture artefact links are present" 1; fi
rm -f /tmp/data-app4-$$.log

# @verify=DATA-APP.5
check_app5() {
  if [ ! -f docs/architecture/c2/manifest.json ]; then
    echo "docs/architecture/c2/manifest.json is not authored yet (P4, being authored in parallel)"
    return 1
  fi
  python3 scripts/model-artefacts.py --check --project C2
}
if check_app5 >/tmp/data-app5-$$.log 2>&1; then verdict DATA-APP.5 "the C2 typed architecture record passes the model-artefacts check" 0; else cat /tmp/data-app5-$$.log; verdict DATA-APP.5 "the C2 typed architecture record passes the model-artefacts check" 1; fi
rm -f /tmp/data-app5-$$.log

echo "data-app-surface: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
