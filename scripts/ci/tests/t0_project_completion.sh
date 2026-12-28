#!/usr/bin/env bash
# T0 project completion — the consolidated delivery harness for project 19 (T0).
#
# @verify=T0C.1 the T0 scenario-runs receipt records the 12 behavioural scenarios passing at the snapshot pin
# @verify=T0C.2 every T0 work package in the A3 plan maps to the declared scenarios and every one has a passing run
# @verify=T0C.3 the lineage drift detector emits no P0/P1 gap on the committed issue registry and the audit self-test passes
# @verify=T0C.4 the board projection harness PB.1-PB.14 passes on the consolidated tree
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "t0_project_completion.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|T0C.1|T0C.2|T0C.3|T0C.4) ;;
  *) echo "t0_project_completion.sh: unknown scenario $only (want T0C.1..T0C.4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*" >&2; fail=1; }

if wants T0C.1; then
  if python3 - <<'PY'
import json
from pathlib import Path

receipt = json.loads(Path("docs/evidence/rework/T0/scenario-runs.json").read_text(encoding="utf-8"))
assert receipt.get("schema") == "scenario-runs/v1", receipt.get("schema")
assert receipt.get("project") == "T0"
baseline = json.loads(Path("docs/evidence/conformance-baseline.json").read_text(encoding="utf-8"))
pin = (baseline.get("snapshot") or {}).get("git_sha")
assert pin, "the conformance baseline carries no snapshot git_sha"
assert (receipt.get("snapshot") or {}).get("git_sha") == pin, (receipt.get("snapshot"), pin)
assert len(str(receipt.get("source_sha") or "")) == 40, receipt.get("source_sha")
runs = receipt.get("runs") or []
assert len(runs) == 12, len(runs)
keys = set()
for run in runs:
    assert run.get("status") == "passed" and run.get("exit") == 0, run
    keys.update(run.get("scenario_keys") or [])
expected = {f"svc-{group}.{i}" for group in ("10", "11", "12") for i in range(1, 5)}
assert keys == expected, sorted(keys ^ expected)
PY
  then
    ok "T0C.1 the T0 scenario-runs receipt records the 12 behavioural scenarios (svc-10.1..svc-12.4) passing at the snapshot pin"
  else
    bad "T0C.1 the T0 scenario-runs receipt is missing or does not bind the 12 scenarios at the snapshot pin"
  fi
fi

if wants T0C.2; then
  if python3 - <<'PY'
import json
from pathlib import Path
import tomllib

plan = json.loads(Path("docs/plans/architecture/a3-remediation-plan.json").read_text(encoding="utf-8"))
project = next(p for p in plan["projects"] if p.get("key") == "T0")
work_packages = [
    n for n in plan["wbs_nodes"]
    if n.get("kind") == "work_package" and n.get("project_id") == project["id"]
]
assert len(work_packages) == 4, [n.get("id") for n in work_packages]
manifest = tomllib.loads(Path("acceptance/programme/T0.toml").read_text(encoding="utf-8"))
declared = {row["id"] for row in manifest.get("scenario") or []}
assert len(declared) == 12, sorted(declared)
receipt = json.loads(Path("docs/evidence/rework/T0/scenario-runs.json").read_text(encoding="utf-8"))
passed = set()
for run in receipt.get("runs") or []:
    if run.get("status") == "passed" and run.get("exit") == 0:
        passed.update(run.get("scenario_keys") or [])
for node in work_packages:
    planned = set(node.get("scenarios") or [])
    assert declared <= planned, (node["id"], sorted(declared - planned))
    assert declared <= passed, (node["id"], sorted(declared - passed))
PY
  then
    ok "T0C.2 all four T0 work packages (WP0-WP3) map to the 12 declared scenarios and every one has a passing run"
  else
    bad "T0C.2 a T0 work package is missing from the A3 plan or lacks a passing run for a declared scenario"
  fi
fi

if wants T0C.3; then
  t0c3=1
  if ! python3 -I - <<'PY'
import importlib.util
import json
from pathlib import Path

root = Path(".").resolve()
spec = importlib.util.spec_from_file_location("audit_programme_conformance", root / "scripts" / "audit-programme-conformance.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
issues = json.loads(Path("docs/design/data/issues.json").read_text(encoding="utf-8"))
found = module.work_package_lineage_gaps(issues)
blocking = [row for row in found if row[1] in ("P0", "P1")]
assert not blocking, f"committed registry emits P0/P1 lineage gaps: {blocking}"
PY
  then
    t0c3=0; bad "T0C.3 the committed issue registry emits a P0/P1 work-package lineage gap"
  fi
  if ! python3 -I scripts/audit-programme-conformance.py --self-test >/dev/null 2>&1; then
    t0c3=0; bad "T0C.3 the conformance audit self-test failed"
  fi
  [ "$t0c3" -eq 1 ] && ok "T0C.3 the lineage drift detector emits no duplicate_work_package_pr P0/P1 gap on the committed registry and the audit self-test passes"
fi

if wants T0C.4; then
  if bash scripts/ci/tests/project_board.sh >/dev/null 2>&1; then
    ok "T0C.4 the board projection harness PB.1-PB.14 passes on the consolidated tree"
  else
    bad "T0C.4 the board projection harness failed on the consolidated tree"
  fi
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
