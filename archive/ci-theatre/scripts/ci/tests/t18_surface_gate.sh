#!/usr/bin/env bash
# t18_surface_gate.sh — the T18 destination registry, development surfaces and unit-harness
# gate (conveyor#3188).
#
# @verify=SURFP1.1 Execution is declared in §10.5 and the coverage record, and the record is current
# @verify=SURFP1.2 execution.spec.ts carries the four-state cases and no Execution four-state gap is reported
# @verify=SURFP2.1 the missing development-surface routes and specs are named gaps at baseline
# @verify=SURFP2.2 the complete development-surface fixture passes and a missing route, spec or state fails by name
# @verify=SURFP3.1 the missing unit harnesses are named gaps and T18.toml requires them
# @verify=SURFP3.2 the harness clause is proved in both directions and test_audit_t18.py is green
#
#   bash scripts/ci/tests/t18_surface_gate.sh              # all six scenarios
#   bash scripts/ci/tests/t18_surface_gate.sh SURFP2.2     # one scenario
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

# ---------------------------------------------------------------- SURFP1.1
if runs SURFP1.1; then
  if out="$(python3 -I - <<'PY' 2>&1
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

root = Path.cwd()


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


cap = load("t18_capability", root / "scripts/ci/tests/t18_capability.py")
errors: list[str] = []
spec_text = (root / "docs/SPEC_V2.md").read_text(encoding="utf-8")
rows = {r["destination"]: r for r in cap.destinations_from_spec(spec_text)}
row = rows.get("Execution")
if row is None:
    errors.append("docs/SPEC_V2.md §10.5 has no Execution row")
else:
    if "/execution" not in row["routes"]:
        errors.append("§10.5 Execution row lacks route /execution")
    if row["spec"] != "execution.spec.ts":
        errors.append(f"§10.5 Execution row spec is {row['spec']!r}, expected execution.spec.ts")
body = cap.section(spec_text, "### 10.5 UI additions", "### 10.6")
exec_line = next(
    (line for line in body.splitlines() if line.lstrip().startswith("|") and "Execution" in line),
    "",
)
if "apps/web/src/screens/execution.rs" not in exec_line:
    errors.append("§10.5 Execution row does not name screen apps/web/src/screens/execution.rs")
if not (root / "apps/web/src/screens/execution.rs").is_file():
    errors.append("apps/web/src/screens/execution.rs is missing")

coverage = json.loads((root / "docs/evidence/v2-coverage.json").read_text(encoding="utf-8"))
entry = next(
    (r for r in coverage.get("rows", []) if r.get("id") == "destination:Execution"), None
)
if entry is None:
    errors.append("docs/evidence/v2-coverage.json has no destination:Execution row")
else:
    if entry.get("verdict") != "exists":
        errors.append(f"destination:Execution verdict is {entry.get('verdict')!r}, expected exists")
    evidence = " ".join(entry.get("evidence", []))
    if "apps/web/src/app.rs: route '/execution' found" not in evidence:
        errors.append("destination:Execution evidence does not record the real route")
    if "apps/web/e2e/execution.spec.ts: present" not in evidence:
        errors.append("destination:Execution evidence does not record the present spec")
proc = subprocess.run(
    [sys.executable, "scripts/build-v2-coverage.py", "--check"],
    capture_output=True,
    text=True,
)
if proc.returncode != 0:
    errors.append(
        f"build-v2-coverage.py --check exited {proc.returncode}: "
        f"{(proc.stderr or proc.stdout).strip()}"
    )
if errors:
    print("; ".join(errors))
    sys.exit(1)
print("Execution row, destination:Execution exists and build-v2-coverage --check exit 0")
PY
)"; then
    ok "SURFP1.1 $(printf '%s' "$out" | tr '\n' ' ')"
  else
    bad "SURFP1.1 $(printf '%s' "$out" | tr '\n' ' ')"
  fi
fi

# ---------------------------------------------------------------- SURFP1.2
if runs SURFP1.2; then
  if out="$(python3 -I - <<'PY' 2>&1
import importlib.util
import re
import subprocess
import sys
from pathlib import Path

root = Path.cwd()


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


cap = load("t18_capability", root / "scripts/ci/tests/t18_capability.py")
errors: list[str] = []
spec_path = root / "apps/web/e2e/execution.spec.ts"
if not spec_path.is_file():
    errors.append("apps/web/e2e/execution.spec.ts is missing")
else:
    text = spec_path.read_text(encoding="utf-8")
    pattern = re.compile(r'^\s*test(?:\.(?:skip|only|fixme))?\(\s*"([^"]+)"', re.M)
    matches = list(pattern.finditer(text))

    def block_for(index: int) -> str:
        end = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        return text[matches[index].start():end]

    for state in cap.STATES:
        blocks = [block_for(i) for i, m in enumerate(matches) if f"[{state}]" in m.group(1)]
        if not any("/execution" in block for block in blocks):
            errors.append(f"execution.spec.ts has no test titled with [{state}] against /execution")
    happy = [block_for(i) for i, m in enumerate(matches) if "[happy]" in m.group(1)]
    if not any("invoke(" in block or "createBoardCard(" in block for block in happy):
        errors.append("execution.spec.ts [happy] case drives no real action")
    if any(re.search(r"page\.route\([^\n]*runs\.list", block) for block in happy):
        errors.append("execution.spec.ts [happy] case stubs runs.list")

destinations = cap.destinations_from_spec(
    (root / "docs/SPEC_V2.md").read_text(encoding="utf-8")
)
exec_rows = [r for r in destinations if r["destination"] == "Execution"]
if not exec_rows:
    errors.append("docs/SPEC_V2.md §10.5 does not declare Execution")
for gap in cap.four_state_gaps(root, exec_rows):
    if "Execution" in gap or "execution.spec.ts" in gap:
        errors.append(gap)
for gap in cap.fixture_hits(root):
    if "execution.rs" in gap:
        errors.append(gap)
proc = subprocess.run(
    [sys.executable, "-I", "scripts/ci/tests/t18_capability.py"],
    capture_output=True,
    text=True,
)
for line in proc.stdout.splitlines():
    if "four-state:" in line and ("Execution" in line or "execution.spec.ts" in line):
        errors.append(f"t18_capability reports an Execution four-state gap: {line.strip()}")
if errors:
    print("; ".join(errors))
    sys.exit(1)
print("execution.spec.ts four-state cases present, no Execution four-state gap, no screen fixture")
PY
)"; then
    ok "SURFP1.2 $(printf '%s' "$out" | tr '\n' ' ')"
  else
    bad "SURFP1.2 $(printf '%s' "$out" | tr '\n' ' ')"
  fi
fi

# ---------------------------------------------------------------- SURFP2.1
# The merged tree has #3179's development surfaces; this scenario proves the baseline-red
# direction on a fixture with the §10.5 rows, routes and specs absent (#3188 P2).
if runs SURFP2.1; then
  if out="$(python3 -I - <<'PY' 2>&1
import importlib.util
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path.cwd()


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


testmod = load("test_audit_t18", root / "scripts/ci/tests/test_audit_t18.py")
errors: list[str] = []
with tempfile.TemporaryDirectory() as tmp_name:
    fixture = Path(tmp_name) / "baseline"
    testmod.complete_gate_fixture(fixture)
    spec_path = fixture / "docs" / "SPEC_V2.md"
    kept = [
        line
        for line in spec_path.read_text(encoding="utf-8").splitlines(keepends=True)
        if not any(
            destination in line
            for destination in ("**Repository connect**", "**Development project**", "**Issue backlog**")
        )
    ]
    spec_path.write_text("".join(kept), encoding="utf-8")
    app_path = fixture / "apps" / "web" / "src" / "app.rs"
    app = app_path.read_text(encoding="utf-8")
    for route, view in (
        ("/repositories", "Repositories"),
        ("/development", "Development"),
        ("/issues", "Issues"),
    ):
        app = app.replace(f'<Route path=path!("{route}") view={view}/> ', "")
    app_path.write_text(app, encoding="utf-8")
    for name in ("repositories.spec.ts", "development.spec.ts", "issues.spec.ts"):
        (fixture / "apps" / "web" / "e2e" / name).unlink()
    proc = subprocess.run(
        [sys.executable, "-I", "scripts/ci/tests/t18_capability.py", "--root", str(fixture)],
        capture_output=True,
        text=True,
    )
    if proc.returncode == 0:
        errors.append("t18_capability.py exited 0; missing development surfaces are not gaps")
    fail_lines = [line for line in proc.stdout.splitlines() if line.startswith("FAIL")]
    required = (
        ("repository-connect", "Repository connect", ("/repositories", "repositories.spec.ts")),
        ("development-project", "Development project", ("/development", "development.spec.ts")),
        ("issue-backlog", "Issue backlog", ("/issues", "issues.spec.ts")),
    )
    for label, destination, names in required:
        if not any(
            destination in line and "missing" in line and any(name in line for name in names)
            for line in fail_lines
        ):
            errors.append(f"no FAIL gap names the missing {label} route or spec ({destination})")
if errors:
    print("; ".join(errors))
    sys.exit(1)
print(
    "t18_capability.py exits non-zero naming the missing repository-connect, "
    "development-project and issue-backlog routes/specs"
)
PY
)"; then
    ok "SURFP2.1 $(printf '%s' "$out" | tr '\n' ' ')"
  else
    bad "SURFP2.1 $(printf '%s' "$out" | tr '\n' ' ')"
  fi
fi

# ---------------------------------------------------------------- SURFP2.2
if runs SURFP2.2; then
  if out="$(python3 -I - <<'PY' 2>&1
import importlib.util
import shutil
import sys
import tempfile
from pathlib import Path

root = Path.cwd()


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


cap = load("t18_capability", root / "scripts/ci/tests/t18_capability.py")
testmod = load("test_audit_t18", root / "scripts/ci/tests/test_audit_t18.py")
errors: list[str] = []
with tempfile.TemporaryDirectory() as tmp_name:
    tmp = Path(tmp_name)
    complete = tmp / "complete"
    testmod.complete_gate_fixture(complete)
    gaps = cap.audit(complete)
    dev = [gap for gap in gaps if "development-surface" in gap]
    if dev:
        errors.append("complete fixture reports development-surface gap(s): " + "; ".join(dev))
    if gaps:
        errors.append("complete fixture reports gap(s): " + "; ".join(gaps[:4]))

    route_broken = tmp / "route"
    shutil.copytree(complete, route_broken)
    app = route_broken / "apps/web/src/app.rs"
    before = app.read_text(encoding="utf-8")
    after = before.replace('<Route path=path!("/repositories") view=Repositories/>', "")
    if after == before:
        errors.append("fixture setup: /repositories route literal not found")
    app.write_text(after, encoding="utf-8")
    route_gaps = "\n".join(cap.audit(route_broken))
    if "/repositories" not in route_gaps or "development-surface" not in route_gaps:
        errors.append("route-removed fixture does not name the missing /repositories route")

    spec_broken = tmp / "spec"
    shutil.copytree(complete, spec_broken)
    (spec_broken / "apps/web/e2e/issues.spec.ts").unlink()
    spec_gaps = "\n".join(cap.audit(spec_broken))
    if "issues.spec.ts" not in spec_gaps or "development-surface" not in spec_gaps:
        errors.append("spec-removed fixture does not name the missing issues.spec.ts spec")

    state_broken = tmp / "state"
    shutil.copytree(complete, state_broken)
    dev_spec = state_broken / "apps/web/e2e/development.spec.ts"
    state_text = dev_spec.read_text(encoding="utf-8")
    changed = state_text.replace("[refusal] refused development", "refused development")
    if changed == state_text:
        errors.append("fixture setup: [refusal] marker not found")
    dev_spec.write_text(changed, encoding="utf-8")
    state_gaps = "\n".join(cap.audit(state_broken))
    if "[refusal]" not in state_gaps or "development.spec.ts" not in state_gaps:
        errors.append(
            "state-removed fixture does not name the missing [refusal] marker on development.spec.ts"
        )
if errors:
    print("; ".join(errors))
    sys.exit(1)
print("complete fixture clean; missing /repositories, issues.spec.ts and [refusal] each named")
PY
)"; then
    ok "SURFP2.2 $(printf '%s' "$out" | tr '\n' ' ')"
  else
    bad "SURFP2.2 $(printf '%s' "$out" | tr '\n' ' ')"
  fi
fi

# ---------------------------------------------------------------- SURFP3.1
# The merged tree carries the #3141/#3179/#3180 harnesses; this scenario proves the missing-
# harness direction on a fixture with the three files removed (#3188 P2/P3).
if runs SURFP3.1; then
  if out="$(python3 -I - <<'PY' 2>&1
import importlib.util
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

root = Path.cwd()


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


testmod = load("test_audit_t18", root / "scripts/ci/tests/test_audit_t18.py")
harnesses = (
    ("scripts/ci/tests/t18_delivery_view.sh", "#3141"),
    ("scripts/ci/tests/t18_development_surfaces.sh", "#3179"),
    ("scripts/ci/tests/repository_scope.sh", "#3180"),
)
errors: list[str] = []
with tempfile.TemporaryDirectory() as tmp_name:
    fixture = Path(tmp_name) / "baseline"
    testmod.complete_gate_fixture(fixture)
    for path, _issue in harnesses:
        (fixture / path).unlink()
    proc = subprocess.run(
        [sys.executable, "-I", "scripts/ci/tests/t18_capability.py", "--root", str(fixture)],
        capture_output=True,
        text=True,
    )
    if proc.returncode == 0:
        errors.append("t18_capability.py exited 0; missing unit harnesses are not gaps")
    fail_lines = [line for line in proc.stdout.splitlines() if line.startswith("FAIL")]
    for path, issue in harnesses:
        if not any(path in line and "missing" in line for line in fail_lines):
            errors.append(f"t18_capability does not name {path} as a missing harness ({issue})")
manifest = tomllib.loads(
    (root / "acceptance/programme/T18.toml").read_text(encoding="utf-8")
)
description = next(
    (c.get("description", "") for c in manifest.get("check", []) if c.get("id") == "T18-capability"),
    "",
)
if not description:
    errors.append("acceptance/programme/T18.toml has no T18-capability description")
for path, _ in harnesses:
    if path not in description:
        errors.append(f"T18.toml T18-capability description does not name {path}")
if "required" not in description.lower():
    errors.append("T18.toml T18-capability description does not mark the harnesses as required evidence")
if errors:
    print("; ".join(errors))
    sys.exit(1)
print("t18_capability.py names the three missing harnesses and T18.toml requires them")
PY
)"; then
    ok "SURFP3.1 $(printf '%s' "$out" | tr '\n' ' ')"
  else
    bad "SURFP3.1 $(printf '%s' "$out" | tr '\n' ' ')"
  fi
fi

# ---------------------------------------------------------------- SURFP3.2
if runs SURFP3.2; then
  if out="$(python3 -I - <<'PY' 2>&1
import importlib.util
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path.cwd()


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


cap = load("t18_capability", root / "scripts/ci/tests/t18_capability.py")
testmod = load("test_audit_t18", root / "scripts/ci/tests/test_audit_t18.py")
errors: list[str] = []
with tempfile.TemporaryDirectory() as tmp_name:
    tmp = Path(tmp_name)
    complete = tmp / "complete"
    testmod.complete_gate_fixture(complete)
    gaps = cap.audit(complete)
    harness = [gap for gap in gaps if gap.startswith("harness:")]
    if harness:
        errors.append("complete fixture reports harness gap(s): " + "; ".join(harness))
    if gaps:
        errors.append("complete fixture reports gap(s): " + "; ".join(gaps[:4]))

    incomplete = tmp / "incomplete"
    shutil.copytree(complete, incomplete)
    (incomplete / "scripts/ci/tests/t18_development_surfaces.sh").unlink()
    incomplete_gaps = "\n".join(cap.audit(incomplete))
    if "t18_development_surfaces.sh" not in incomplete_gaps or "harness:" not in incomplete_gaps:
        errors.append(
            "incomplete fixture does not name the missing t18_development_surfaces.sh harness"
        )
proc = subprocess.run(
    [sys.executable, "-I", "scripts/ci/tests/test_audit_t18.py"],
    capture_output=True,
    text=True,
)
if proc.returncode != 0:
    detail = (proc.stderr or proc.stdout).strip()[-300:]
    errors.append(f"test_audit_t18.py exited {proc.returncode}: {detail}")
if errors:
    print("; ".join(errors))
    sys.exit(1)
print("harness clause holds in both directions and test_audit_t18.py is green")
PY
)"; then
    ok "SURFP3.2 $(printf '%s' "$out" | tr '\n' ' ')"
  else
    bad "SURFP3.2 $(printf '%s' "$out" | tr '\n' ' ')"
  fi
fi

exit "$fail"
