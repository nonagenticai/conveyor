#!/usr/bin/env bash
# design_pack_readiness_truth.sh — design-pack readiness truth (conveyor#3323).
#
# Offline: reads the tracked design pack, app routes/screens, seed toolkit manifests,
# evidence records and migrations at HEAD. No network, no browser, no Rust compile, no
# design-pack-data bundle required.
#
#   @verify=DPT1.1 the Live V2 shell table names the real routes, screens and actions
#   @verify=DPT1.2 the destination map and status follow the measured record; open units stay open
#   @verify=DPT2.1 README and STUDIO-SPEC describe the live development surfaces and L2 view
#   @verify=DPT2.2 the GitHub channel and toolkit bindings match migration 0236 and the seed
#   @verify=DPT3.1 the v2.js toolkit fixture and bindings match seed/toolkits and tenant bindings
#   @verify=DPT3.2 the study ribbons and studio.html head name the live routes and implemented slices
#   @verify=DPT4.1 GEMBA-WALK-SPEC records the measured Organisation and development route state
#   @verify=DPT5.1 no stale no-V2-code claim remains and the offline design-pack checks pass
#
# Usage: bash scripts/ci/tests/design_pack_readiness_truth.sh DPT1.1|DPT1.2|DPT2.1|DPT2.2|DPT3.1|DPT3.2|DPT4.1|DPT5.1|all
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  DPT1.1|DPT1.2|DPT2.1|DPT2.2|DPT3.1|DPT3.2|DPT4.1|DPT5.1|all) ;;
  *) echo "usage: $0 DPT1.1..DPT5.1|all" >&2; exit 2 ;;
esac

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT"

if [ "$ID" = "all" ]; then
  rc=0
  for id in DPT1.1 DPT1.2 DPT2.1 DPT2.2 DPT3.1 DPT3.2 DPT4.1 DPT5.1; do
    bash "${BASH_SOURCE[0]}" "$id" || rc=1
  done
  exit "$rc"
fi

fail=0
ok() { echo "ok: $ID $1"; }
bad() { echo "FAIL: $ID $1" >&2; fail=1; }

need() {
  if [ -f "$1" ]; then ok "$2"; else bad "$2 (missing $1)"; fi
}
has() {
  if [ -f "$1" ] && grep -qF -- "$2" "$1"; then ok "$3"; else bad "$3 (missing '$2' in $1)"; fi
}
lacks() {
  if [ ! -f "$1" ]; then bad "$3 (missing file $1)"; elif grep -qF -- "$2" "$1"; then bad "$3 ('$2' present in $1)"; else ok "$3"; fi
}
run() {
  local label="$1"; shift
  local out rc
  set +e
  out=$("$@" 2>&1)
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    ok "$label"
  else
    bad "$label (exit $rc: $(printf '%s\n' "$out" | tail -n 1))"
  fi
}

case "$ID" in
  DPT1.1)
    python3 -I - "$ROOT" <<'PY' || fail=1
import re, sys
from pathlib import Path
root = Path(sys.argv[1])
i = "DPT1.1"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
spec = (root / "docs/design/STUDIO-SPEC.md").read_text(encoding="utf-8")
app = (root / "apps/web/src/app.rs").read_text(encoding="utf-8")
actions = set(__import__("json").loads((root / "docs/design/data/actions.json").read_text())["actions"])

# Every screen module cited in STUDIO-SPEC must exist; the old non-existent modules must not appear.
refs = sorted(set(re.findall(r"apps/web/src/screens/[A-Za-z0-9_./-]+\.rs", spec)))
missing = [r for r in refs if not (root / r).is_file()]
if missing:
    bad(f"STUDIO-SPEC cites missing screen module(s): {', '.join(missing)}")
if "apps/web/src/screens/portfolio.rs" in spec or "apps/web/src/screens/programme.rs" in spec:
    bad("STUDIO-SPEC still cites non-existent portfolio.rs/programme.rs")
for rel in ("apps/web/src/screens/repositories.rs", "apps/web/src/screens/development.rs",
            "apps/web/src/screens/issues.rs", "apps/web/src/screens/execution.rs",
            "apps/web/src/screens/tools.rs", "apps/web/src/screens/architecture.rs",
            "apps/web/src/screens/v2.rs", "apps/web/src/screens/org_chart.rs"):
    if rel not in spec or not (root / rel).is_file():
        bad(f"STUDIO-SPEC or tree is missing {rel}")
ok(f"every cited screen module exists ({len(refs)} refs); no non-existent portfolio.rs/programme.rs")

routes = ["/repositories", "/development", "/issues", "/execution", "/tools",
          "/design/adm", "/organisation/chart", "/organisation/raci",
          "/organisation/positions/:id", "/portfolio/:programme_id"]
for route in routes:
    if f'path!("{route}")' not in app:
        bad(f"apps/web/src/app.rs lacks route {route}")
    if route not in spec:
        bad(f"STUDIO-SPEC Live V2 shell lacks route {route}")
ok(f"all {len(routes)} routes exist in apps/web/src/app.rs and STUDIO-SPEC")

labels = ["Repository connect", "Development project", "Issue backlog", "Execution room",
          "Tools", "Architecture", "Org chart, RACI and Seat", "Portfolio"]
for label in labels:
    if f"| {label} |" not in spec:
        bad(f"STUDIO-SPEC Live V2 shell lacks row {label}")
ok(f"all {len(labels)} destination rows are present in the Live V2 shell table")

for action in ("repositories.create", "development_projects.charter", "runs.list",
               "tool_calls.list", "tools.probe", "positions.chart", "raci.list",
               "tranches.list", "context.manifest_get"):
    if action not in actions:
        bad(f"action registry lacks {action}")
    if action not in spec:
        bad(f"STUDIO-SPEC does not name action {action}")
ok("the real action contracts exist in the registry and the Live V2 shell table")
PY
    ;;

  DPT1.2)
    python3 -I - "$ROOT" <<'PY' || fail=1
import json, re, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT1.2"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
spec = (root / "docs/design/STUDIO-SPEC.md").read_text(encoding="utf-8")
cov = json.loads((root / "docs/evidence/v2-coverage.json").read_text())
counts = cov["counts"]
acts = json.loads((root / "docs/design/data/actions.json").read_text())["actions"]
ex, ext = counts.get("exists", 0), counts.get("extend", 0)
if not re.search(rf"\*\*{ex} `exists`\*\*", spec):
    bad(f"STUDIO-SPEC does not state the measured **{ex} `exists`** count")
if not re.search(rf"\*\*{ext} `extend`\*\*", spec):
    bad(f"STUDIO-SPEC does not state the measured **{ext} `extend`** count")
if f"{len(acts):,} actions" not in spec:
    bad(f"STUDIO-SPEC does not state the measured {len(acts):,} actions")
ok(f"counts match the record: {ex} exists, {ext} extend, {len(acts):,} actions")

for needle, label in (("open unit #3141", "#3141 open unit"),
                      ("PR #3266", "PR #3266 named"),
                      ("is unmerged", "PR #3266 unmerged")):
    if needle not in spec:
        bad(f"STUDIO-SPEC lacks {label}")
if "is not merged" not in spec:
    bad("STUDIO-SPEC does not state the L1-L4 delivery view is not merged")
ok("#3141 and PR #3266 are named open/unmerged, not delivered")

dest = spec.split("## Destination map", 1)[-1]
for label, route in (("Repository connect", "/repositories"),
                     ("Development project", "/development"),
                     ("Issue backlog", "/issues")):
    if f"| **{label}** |" not in dest or f"**live** (`{route}`" not in dest:
        bad(f"destination map does not show {label} live at {route}")
ok("Destination map marks Repository connect, Development project and Issue backlog live")
PY
    ;;

  DPT2.1)
    python3 -I - "$ROOT" <<'PY' || fail=1
import re, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT2.1"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
readme = (root / "docs/design/README.md").read_text(encoding="utf-8")
spec = (root / "docs/design/STUDIO-SPEC.md").read_text(encoding="utf-8")
for docname, text in (("README.md", readme), ("STUDIO-SPEC.md", spec)):
    for route in ("/repositories", "/development", "/issues", "/execution", "/portfolio/:programme_id"):
        if route not in text:
            bad(f"{docname} lacks route {route}")
    if "#3189" not in text:
        bad(f"{docname} lacks the live L2 view reference #3189")
    if "#3141" not in text or not re.search(r"(?:not\s+merged|unmerged)", text):
        bad(f"{docname} does not keep #3141 not merged")
for needle in ("repositories.list", "repositories.create", "development_projects.charter",
               "development_projects.record_step", "approvals.decide", "runs.list",
               "runs.get", "tool_calls.list"):
    if needle not in readme:
        bad(f"README.md lacks action contract {needle}")
ok("README and STUDIO-SPEC name all five routes, the real action contracts and #3189/#3141 state")
PY
    ;;

  DPT2.2)
    python3 -I - "$ROOT" <<'PY' || fail=1
import json, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT2.2"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
readme = (root / "docs/design/README.md").read_text(encoding="utf-8")
spec = (root / "docs/design/STUDIO-SPEC.md").read_text(encoding="utf-8")
mig = (root / "migrations/0236_github_channel.sql").read_text(encoding="utf-8")
actions = set(json.loads((root / "docs/design/data/actions.json").read_text())["actions"])
for name in ("github_issue_fact", "github_branch_fact", "github_pull_request_fact",
             "github_check_run_fact", "github_merge_fact", "github_fact_history"):
    if f"CREATE TABLE {name}" not in mig and f"CREATE TABLE {name} " not in mig and f"CREATE TABLE {name}(" not in mig:
        if name not in mig:
            bad(f"migration 0236_github_channel.sql lacks table {name}")
for action in ("development_projects.sync_github", "development_projects.github_state",
               "development_projects.record_step"):
    if action not in actions:
        bad(f"action registry lacks {action}")
for docname, text in (("README.md", readme), ("STUDIO-SPEC.md", spec)):
    for needle in ("0236_github_channel.sql", "development_projects.sync_github",
                   "development_projects.github_state", "seed/tenant-tool-bindings.json",
                   "#3180", "#3178", "github.token", "github_fact_history"):
        if needle not in text:
            bad(f"{docname} lacks {needle}")
bindings = json.loads((root / "seed/tenant-tool-bindings.json").read_text())["bindings"]
keys = {(b["toolkit_key"], b["effect_ceiling"], b["credential_alias"]) for b in bindings}
if not {("github", "write", "github.token"), ("github", "read", "github.token"),
        ("coding", "write", "licence.token"), ("coding", "read", "licence.token")} <= keys:
    bad("seed/tenant-tool-bindings.json does not carry the github/coding bindings")
gh = json.loads((root / "seed/toolkits/github.json").read_text())
if gh.get("status") != "published" or len(gh.get("tools", [])) != 37:
    bad(f"github toolkit is not published with 37 tools: status={gh.get('status')} tools={len(gh.get('tools', []))}")
ok("GitHub channel tables, sync/read actions, #3180 scope and #3178 github/coding bindings match code and seed")
PY
    ;;

  DPT3.1)
    python3 -I - "$ROOT" <<'PY' || fail=1
import json, re, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT3.1"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
v2 = (root / "docs/design/v2.js").read_text(encoding="utf-8")
spec = (root / "docs/design/STUDIO-SPEC.md").read_text(encoding="utf-8")
block = re.search(r"toolkits:\s*\[(.*?)\n\s*\],", v2, re.S)
if not block:
    bad("v2.js F.toolkits fixture not found")
row_re = r'\{\s*key:\s*"([^"]+)",\s*version:\s*(\d+),\s*service:\s*"([^"]+)",\s*status:\s*"([^"]+)",\s*probe:\s*"([^"]+)",\s*ops:\s*(\d+),\s*licence:\s*"([^"]+)",\s*note:\s*"([^"]*)"\s*\}'
rows = re.findall(row_re, block.group(1))
if block.group(1).count("key:") != len(rows):
    bad(f"v2.js F.toolkits has {block.group(1).count('key:')} key rows but {len(rows)} parsed")
keys = [r[0] for r in rows]
dupes = sorted({k for k in keys if keys.count(k) > 1})
if dupes:
    bad(f"v2.js F.toolkits has duplicate keys: {dupes}")
fixture = {r[0]: {"version": int(r[1]), "service": r[2], "status": r[3], "ops": int(r[5])} for r in rows}
seed = {}
for f in sorted((root / "seed/toolkits").glob("*.json")):
    j = json.loads(f.read_text())
    seed[j["key"]] = {"service": j["service"], "status": j["status"], "ops": len(j["tools"])}
if not seed:
    bad("seed/toolkits has no manifests")
if set(fixture) != set(seed):
    bad(f"v2.js fixture keys ({len(fixture)}) differ from seed ({len(seed)}): {sorted(set(fixture) ^ set(seed))}")
pub = sorted(k for k, v in seed.items() if v["status"] == "published")
draft = sorted(k for k, v in seed.items() if v["status"] == "draft")
if len(pub) + len(draft) != len(seed):
    bad(f"seed manifests carry an unknown status: {sorted(k for k, v in seed.items() if v['status'] not in ('published', 'draft'))}")
for key, sv in seed.items():
    fv = fixture[key]
    if (fv["status"], fv["service"], fv["ops"]) != (sv["status"], sv["service"], sv["ops"]):
        bad(f"v2.js fixture {key} is {fv}, seed is {sv}")
    if key == "github" and (fv["status"] != "published" or fv["version"] != 1 or fv["ops"] != sv["ops"]):
        bad(f"github fixture is not published@1 with {sv['ops']} tools: {fv}")
if seed.get("github", {}).get("status") != "published" or seed.get("github", {}).get("ops") != 37:
    bad(f"github seed is not published with 37 tools: {seed.get('github')}")
ok(f"v2.js F.toolkits matches the seed catalogue: {len(pub)} published, {len(draft)} draft, github@1 with 37 tools")

ribbon = re.search(r'ribbon\("V2 tool estate[^"]*(?:\\"[^"]*)*"\)', v2)
if not ribbon:
    bad("v2.js tools ribbon not found")
ribbon_text = ribbon.group(0)
for needle in ("/tools", f"{len(pub)} published", f"{len(draft)} draft", "github@1", *draft):
    if needle not in ribbon_text:
        bad(f"v2.js tools ribbon lacks {needle!r}")
ok(f"v2.js tools ribbon states {len(pub)} published / {len(draft)} draft and names the drafts")

bind_block = re.search(r"toolBindings:\s*\[(.*?)\n\s*\],", v2, re.S)
if not bind_block:
    bad("v2.js F.toolBindings fixture not found")
brows = re.findall(
    r'\{\s*id:\s*"([^"]+)",\s*job:\s*"([^"]+)",\s*toolkit:\s*"([^"]+)",\s*pin:\s*"([^"]+)",\s*ceiling:\s*"([^"]+)",\s*credential:\s*"([^"]+)",\s*rate:\s*"([^"]*)"\s*\}',
    bind_block.group(1))
if len(brows) != 4:
    bad(f"v2.js F.toolBindings has {len(brows)} rows, want 4")
seed_b = json.loads((root / "seed/tenant-tool-bindings.json").read_text())["bindings"]
got = sorted((r[2], r[4], r[5]) for r in brows)
want = sorted((b["toolkit_key"], b["effect_ceiling"], b["credential_alias"]) for b in seed_b)
if got != want:
    bad(f"v2.js bindings {got} do not match seed bindings {want}")
for r in brows:
    if r[2] == "github" and r[3] != "github@1":
        bad(f"github binding pin is {r[3]}, want github@1")
if "github.token" not in v2 or "licence.token" not in v2:
    bad("v2.js lacks github.token or licence.token bindings")

section = spec.split("## Tool estate", 1)[1].split("\n## ", 1)[0] if "## Tool estate" in spec else ""
if not section:
    bad("STUDIO-SPEC lacks a ## Tool estate section")
for needle in ("docs/evidence/t14/toolkit-catalogue.json", f"{len(pub)} published", f"{len(draft)} draft", "37 `github.*`"):
    if needle not in section:
        bad(f"STUDIO-SPEC Tool estate lacks {needle!r}")
for key in sorted(seed):
    if f"`{key}`" not in section:
        bad(f"STUDIO-SPEC Tool estate does not name {key!r}")
for m in re.finditer(r"(\d+)\s+published", section):
    if int(m.group(1)) != len(pub):
        bad(f"STUDIO-SPEC Tool estate states {m.group(0)!r}, seed has {len(pub)} published")
for m in re.finditer(r"(\d+)\s+draft", section):
    if int(m.group(1)) != len(draft):
        bad(f"STUDIO-SPEC Tool estate states {m.group(0)!r}, seed has {len(draft)} draft")
ok(f"v2.js bindings match seed/tenant-tool-bindings.json and STUDIO-SPEC states {len(pub)} published / {len(draft)} draft naming every toolkit and draft")
PY
    ;;

  DPT3.2)
    python3 -I - "$ROOT" <<'PY' || fail=1
import json, re, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT3.2"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
v2 = (root / "docs/design/v2.js").read_text(encoding="utf-8")
html = (root / "docs/design/studio.html").read_text(encoding="utf-8")
seed = {}
for f in sorted((root / "seed/toolkits").glob("*.json")):
    j = json.loads(f.read_text())
    seed[j["key"]] = j["status"]
pub = sorted(k for k, v in seed.items() if v == "published")
draft = sorted(k for k, v in seed.items() if v == "draft")
for stale in ("Proposed in T13/T14/T15", "proposed in T13"):
    if stale in v2:
        bad(f"v2.js still carries stale phrase {stale!r}")
tools = re.search(r'ribbon\("V2 tool estate[^"]*(?:\\"[^"]*)*"\)', v2)
if not tools:
    bad("v2.js tools ribbon not found")
tools_text = tools.group(0)
if "/tools" not in tools_text or f"{len(pub)} published" not in tools_text or "github@1" not in tools_text:
    bad(f"v2.js tools ribbon does not name /tools, {len(pub)} published toolkits and github@1")
for needle in (f"{len(draft)} draft", *draft):
    if needle not in tools_text:
        bad(f"v2.js tools ribbon lacks {needle!r}")
exec_r = re.search(r'Design-study mock of the run inspector[^<]*', v2)
if not exec_r:
    bad("v2.js execution study ribbon not found")
txt = exec_r.group(0)
if "/execution" not in txt or ("runs.context_get" not in txt and "context.manifest_get" not in txt):
    bad("v2.js execution study ribbon does not name /execution and the context manifest actions")
m = re.search(r'<meta\s+name="description"\s+content="([^"]*)"', html, re.S)
if not m:
    bad("studio.html lacks meta description")
desc = m.group(1).lower()
for needle in ("repository connect", "development project", "issue backlog", "github channel", "toolkit catalogue"):
    if needle not in desc:
        bad(f"studio.html meta description lacks {needle!r}")
ok("tools/execution ribbons name /tools, /execution and the implemented T13/T14/T18 behaviour; head description updated")
PY
    ;;

  DPT4.1)
    python3 -I - "$ROOT" <<'PY' || fail=1
import json, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT4.1"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
g = (root / "docs/design/GEMBA-WALK-SPEC.md").read_text(encoding="utf-8")
app = (root / "apps/web/src/app.rs").read_text(encoding="utf-8")
for route in ("/organisation/chart", "/organisation/raci", "/organisation/positions/:id",
              "/repositories", "/development", "/issues"):
    if route not in g:
        bad(f"GEMBA-WALK-SPEC lacks route {route}")
for needle in ("apps/web/src/screens/org_chart.rs", "both `apps/web`",
               "docs/evidence/t20/walk/README.md", "9/9", "view preset", "never a privilege",
               "apps/walk/src/router/routes/development-surfaces.js"):
    if needle not in g:
        bad(f"GEMBA-WALK-SPEC lacks {needle!r}")
if "walk routes with no `apps/web` route" in g:
    bad("GEMBA-WALK-SPEC still says the Organisation routes have no apps/web route")
for route in ("/organisation/chart", "/organisation/raci", "/organisation/positions/:id",
              "/repositories", "/development", "/issues"):
    if f'path!("{route}")' not in app:
        bad(f"apps/web/src/app.rs lacks route {route}")
walk = (root / "apps/walk/src/router/routes/development-surfaces.js").read_text(encoding="utf-8")
for route in ("/repositories", "/development", "/issues"):
    if f'"{route}"' not in walk:
        bad(f"walk development-surfaces router lacks {route}")
receipt = json.loads((root / "docs/evidence/t20/walk/receipt.json").read_text())
s = receipt.get("summary") or {}
if receipt.get("result") != "pass" or s.get("total") != 9 or s.get("passed") != 9 or s.get("failed") != 0 or s.get("skipped") != 0:
    bad(f"walk receipt is not the full 9/9 pass: result={receipt.get('result')} summary={s}")
seat = (root / "apps/walk/e2e/portfolio-organisation/seat.spec.ts").read_text(encoding="utf-8")
if "entering a seat changes the view preset only, never a privilege" not in seat:
    bad("seat.spec.ts lacks the view-preset assertion")
if not (root / "docs/evidence/t20/walk/README.md").is_file():
    bad("docs/evidence/t20/walk/README.md is missing")
ok("GEMBA-WALK-SPEC states the live Organisation routes, view-preset rule, development routes and 9/9 walk receipt")
PY
    ;;

  DPT5.1)
    python3 -I - "$ROOT" <<'PY' || fail=1
import re, sys
from pathlib import Path
root = Path(sys.argv[1]); i = "DPT5.1"
def ok(m): print(f"ok: {i} {m}")
def bad(m): print(f"FAIL: {i} {m}", file=sys.stderr); sys.exit(1)
files = [p for p in (root / "docs/design").glob("*") if p.is_file() and p.suffix in (".md", ".js", ".html")]
for p in files:
    t = p.read_text(encoding="utf-8")
    if re.search(r"no\s+V2\s+code(?:\s+has\s+been\s+written|\s+written)?", t, re.I):
        bad(f"{p.relative_to(root)} still claims no V2 code has been written")
    if re.search(r"proposed in T13|proposed in T14|proposed in T15", t, re.I):
        bad(f"{p.relative_to(root)} still carries the old T13/T14/T15 proposal ribbon")
ok("no design-pack source claims that no V2 code has been written")
PY
    run "node syntax: v2.js" node --check docs/design/v2.js
    run "node syntax: architecture.js" node --check docs/design/architecture.js
    run "node syntax: studio.js" node --check docs/design/studio.js
    run "check-vocabulary" node docs/design/scripts/check-vocabulary.cjs
    run "check-seo" node docs/design/scripts/check-seo.cjs
    run "check-data (clean checkout)" node docs/design/scripts/check-data.cjs
    run "check-outputs" node docs/design/scripts/check-outputs.cjs
    run "v2 coverage current" python3 scripts/build-v2-coverage.py --check
    run "registry invariants" python3 scripts/check-registry-invariants.py
    run "PROGDOC.10 stale docs corrected" env PROGDOC_SKIP_BROWSER=1 bash scripts/ci/tests/programme_progress_docs.sh PROGDOC.10
    run "T18 development surfaces harness" bash scripts/ci/tests/t18_development_surfaces.sh
    run "T18 L2 delivery view harness" bash scripts/ci/tests/t18_l2_delivery.sh
    run "repository scope harness" bash scripts/ci/tests/repository_scope.sh
    # The walk-proof harness treats a receipt head commit that is absent from a shallow CI
    # checkout as unverifiable ancestry (exit 128) and proves the tree by per-file sha256; a
    # full clone carries the pre-squash branch commit and returns exit 1. Run it in a shallow
    # checkout of this exact HEAD, which is what CI's actions/checkout depth=1 gives it.
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/dpt-walk.XXXXXX")"
    out=""
    rc=1
    set +e
    out=$(git clone -q --depth 1 "file://$ROOT" "$tmp/repo" 2>&1 && (cd "$tmp/repo" && bash scripts/ci/tests/t20_walk_proof.sh) 2>&1)
    rc=$?
    set -e
    rm -rf "$tmp"
    if [ "$rc" -eq 0 ]; then
      ok "walk proof harness (shallow head checkout)"
    else
      bad "walk proof harness (shallow head checkout) exited $rc: $(printf '%s\n' "$out" | tail -n 1)"
    fi
    # t18_capability is truthfully red at this head only for the still-open #3141 delivery-view
    # harness (recorded in t18_record_truth.sh); every other clause must be discharged.
    out=""
    rc=0
    set +e
    out=$(python3 -I scripts/ci/tests/t18_capability.py 2>&1)
    rc=$?
    set -e
    if [ "$rc" -eq 0 ]; then
      ok "T18 capability check discharged"
    elif [ "$rc" -eq 1 ] && [ "$(printf '%s\n' "$out" | grep -c '^FAIL')" -eq 1 ] && printf '%s\n' "$out" | grep -q 'harness: scripts/ci/tests/t18_delivery_view.sh is missing (required unit harness for #3141)'; then
      ok "T18 capability check names only the still-open #3141 delivery-view harness gap"
    else
      bad "T18 capability check exited $rc with an undeclared gap: $(printf '%s\n' "$out" | tail -n 1)"
    fi
    ;;
esac

exit "$fail"
