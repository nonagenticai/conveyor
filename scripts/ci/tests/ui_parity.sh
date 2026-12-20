#!/usr/bin/env bash
# The UI parity ledger's acceptance harness (issue #2666).
#
#   ui_parity.sh            run all five scenarios
#   ui_parity.sh UIPARITY.1 run one (prints `ok: UIPARITY.1` on success)
#
# No network, no database, no clock: the ledger reads the repository tree and, for --check, an
# --open-issues JSON file standing in for the live GitHub state.
#
#   @verify=UIPARITY.1 — every studio page and workbench flow has a verdict row with evidence
#   @verify=UIPARITY.2 — a walk read absent from the console screen is reported
#   @verify=UIPARITY.3 — --check refuses an unowned gap and names a closed owner
#   @verify=UIPARITY.4 — the risk and governance mock pages are live rows with screen and spec evidence
#   @verify=UIPARITY.5 — checks-fast runs this harness
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

B="scripts/build-ui-parity.py"
WANT="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

if run UIPARITY.1; then
python3 - "$B" <<'PY' && ok UIPARITY.1 || bad UIPARITY.1
import json, re, subprocess, sys
out = subprocess.run(["python3", sys.argv[1], "--print"], capture_output=True, text=True)
assert out.returncode == 0, out.stderr
ledger = json.loads(out.stdout)
v2 = open("docs/design/v2.js").read().splitlines()
start = next(i for i, l in enumerate(v2) if l.strip() == "const pages = {")
keys = []
for l in v2[start + 1:]:
    if l.startswith("  };"):
        break
    m = re.match(r"^    ([a-zA-Z][a-zA-Z0-9_]*)\s*[:,]", l)
    if m:
        keys.append(m.group(1))
ids = {(r["section"], r["id"]) for r in ledger["rows"]}
missing = [k for k in keys if ("studio-page", k) not in ids]
assert not missing, f"mock pages without a row: {missing}"
for flow in ["workbench-shell", "effective-configuration", "sources-retrieval", "memory",
             "explain-context", "evaluation", "review-release"]:
    assert ("workbench", flow) in ids, f"workbench flow {flow} has no row"
for row in ledger["rows"]:
    assert row["verdict"] in {"live", "partial", "absent", "backend-absent", "pack-only", "exempt"}, row
    assert row["evidence"], f"row without evidence: {row}"
    if row["verdict"] in {"partial", "absent", "backend-absent"}:
        assert row.get("owner"), f"gap without an owner: {row}"
PY
fi

FIX="$(mktemp -d)"
trap 'rm -rf "$FIX"' EXIT
mkdir -p "$FIX/docs/design/data" "$FIX/docs/evidence" "$FIX/crates/walk-game/data" \
         "$FIX/apps/web/src/screens" "$FIX/apps/web/e2e"
cat > "$FIX/docs/design/v2.js" <<'EOF'
const pages = {
    alpha,
    ghost,
  };
EOF
cat > "$FIX/docs/design/data/actions.json" <<'EOF'
{"actions": {"foo.list": {}, "bar.read": {}}}
EOF
cat > "$FIX/docs/evidence/walk-census.json" <<'EOF'
{"routes": [{"pattern": "/x"}]}
EOF
cat > "$FIX/crates/walk-game/data/screens.json" <<'EOF'
{"screens": [{"path": "/x", "title": "X", "reads": [{"action": "foo.list"}, {"action": "bar.read"}]}]}
EOF
cat > "$FIX/apps/web/src/app.rs" <<'EOF'
<Route path=path!("/x") view=ScreenX/>
EOF
cat > "$FIX/apps/web/src/screens/screen_x.rs" <<'EOF'
pub fn ScreenX() -> impl IntoView { "bar.read" }
EOF
cat > "$FIX/apps/web/src/status.rs" <<'EOF'
pub fn StatusRail() {}
EOF
cat > "$FIX/apps/web/e2e/x.spec.ts" <<'EOF'
await page.goto("/x");
EOF

if run UIPARITY.2; then
python3 - "$B" "$FIX" <<'PY' && ok UIPARITY.2 || bad UIPARITY.2
import json, subprocess, sys
out = subprocess.run(["python3", sys.argv[1], "--root", sys.argv[2], "--print"],
                     capture_output=True, text=True)
assert out.returncode == 0, out.stderr
ledger = json.loads(out.stdout)
rows = [r for r in ledger["rows"] if r["section"] == "walk-read" and r["id"] == "/x"]
assert len(rows) == 1, ledger["rows"]
row = rows[0]
assert row["verdict"] == "partial", row
assert "foo.list" in row["note"] and "bar.read" not in row["note"], row["note"]
PY
fi

if run UIPARITY.3; then
python3 - "$B" "$FIX" <<'PY' && ok UIPARITY.3 || bad UIPARITY.3
import json, subprocess, sys, tempfile
script, fix = sys.argv[1], sys.argv[2]

# 1. The fixture carries an unowned gap (the unknown mock page `ghost`): --check refuses it.
out = subprocess.run(["python3", script, "--root", fix, "--check"], capture_output=True, text=True)
assert out.returncode == 1, (out.returncode, out.stdout)
assert "unowned gap: studio-page/ghost" in out.stdout, out.stdout

# 2. The committed ledger passes when every owner issue is open, and fails naming a closed one.
live = json.loads(subprocess.run(["python3", script, "--print"], capture_output=True, text=True).stdout)
owners = sorted({r["owner"] for r in live["rows"] if r.get("owner")})
root_args = []
if not owners:
    # No owned gaps remain in the committed ledger; exercise the owner check on a synthetic
    # gap fixture with one live studio page and one partial walk read owned by #2673.
    import shutil
    gapfix = tempfile.mkdtemp()
    shutil.copytree(fix, gapfix, dirs_exist_ok=True)
    open(f"{gapfix}/docs/design/v2.js", "w").write("const pages = {\n    risk,\n  };\n")
    open(f"{gapfix}/apps/web/src/app.rs", "w").write(
        '// game_url\n<Route path=path!("/risks") view=Risk/>\n<Route path=path!("/x") view=ScreenX/>\n'
    )
    open(f"{gapfix}/apps/web/src/status.rs", "w").write(
        'const BUILDING: &str = "fixture";\n// andon.state approvals.list\n'
    )
    open(f"{gapfix}/apps/web/e2e/risks.spec.ts", "w").write('await page.goto("/risks");\n')
    open(f"{gapfix}/apps/web/src/screens/risk.rs", "w").write(
        'pub fn Risk() -> impl IntoView { "bar.read" }\n'
    )
    root_args = ["--root", gapfix]
    live = json.loads(subprocess.run(["python3", script, "--print", *root_args], capture_output=True, text=True).stdout)
    owners = sorted({r["owner"] for r in live["rows"] if r.get("owner")})
assert owners, "the owner-check fixture has no owned gap"
open_map = {str(n): "OPEN" for n in owners}
with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as fh:
    json.dump(open_map, fh)
    opened = fh.name
out = subprocess.run(["python3", script, *root_args, "--check", "--open-issues", opened], capture_output=True, text=True)
assert out.returncode == 0, (out.returncode, out.stdout, out.stderr)

closed = dict(open_map)
closed[str(owners[0])] = "CLOSED"
with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as fh:
    json.dump(closed, fh)
    shut = fh.name
out = subprocess.run(["python3", script, *root_args, "--check", "--open-issues", shut], capture_output=True, text=True)
assert out.returncode == 1, (out.returncode, out.stdout)
assert f"gap owner #{owners[0]} is CLOSED" in out.stdout, out.stdout
PY
fi

if run UIPARITY.4; then
python3 - "$B" <<'PY' && ok UIPARITY.4 || bad UIPARITY.4
import json, subprocess, sys
out = subprocess.run(["python3", sys.argv[1], "--print"], capture_output=True, text=True)
assert out.returncode == 0, out.stderr
ledger = json.loads(out.stdout)
for key, screen, spec in [
    ("risk", "apps/web/src/screens/risks.rs", "apps/web/e2e/risks.spec.ts"),
    ("governance", "apps/web/src/screens/governance.rs", "apps/web/e2e/governance.spec.ts"),
]:
    rows = [r for r in ledger["rows"] if r["section"] == "studio-page" and r["id"] == key]
    assert len(rows) == 1, (key, rows)
    row = rows[0]
    assert row["verdict"] == "live", row
    assert any(screen in item for item in row["evidence"]), row
    assert any(spec in item for item in row["evidence"]), row
flow = [r for r in ledger["rows"] if r["section"] == "workbench" and r["id"] == "explain-context"]
assert len(flow) == 1, flow
assert flow[0]["verdict"] == "live", flow[0]
assert any("apps/web/src/screens/knowledge.rs" in item for item in flow[0]["evidence"]), flow[0]
assert any("apps/web/e2e/knowledge.spec.ts" in item for item in flow[0]["evidence"]), flow[0]
PY
fi

if run UIPARITY.5; then
python3 - <<'PY' && ok UIPARITY.5 || bad UIPARITY.5
import re
workflow = open(".github/workflows/ci-public.yml").read()
job = re.search(r"(?ms)^  checks-fast:\n(.*?)(?=^  [A-Za-z0-9_-]+:\n|\Z)", workflow)
assert job, "checks-fast job missing from .github/workflows/ci-public.yml"
block = job.group(1)
assert "- name: UI parity ledger fixtures" in block, "checks-fast has no UI parity ledger fixtures step"
assert "run: bash scripts/ci/tests/ui_parity.sh" in block, "checks-fast does not run scripts/ci/tests/ui_parity.sh"
PY
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "ui parity: all scenarios passed"
