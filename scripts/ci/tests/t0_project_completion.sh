#!/usr/bin/env bash
# T0 project completion — the consolidated delivery harness for project 19 (T0).
#
# @verify=T0C.1 the T0 scenario-runs receipt records a run of exactly the 15 declared scenarios at the snapshot pin; the scope gate decides whether they passed
# @verify=T0C.2 the four T0 work packages in the A3 plan divide the declared scenarios, and each records the result its runs have in the receipt; an accepted one needs a pass
# @verify=T0C.3 the work-package lineage drift rules are declared in the conformance standard and standards-coverage register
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
import tomllib

receipt = json.loads(Path("docs/evidence/rework/T0/scenario-runs.json").read_text(encoding="utf-8"))
assert receipt.get("schema") == "scenario-runs/v1", receipt.get("schema")
assert receipt.get("project") == "T0"
baseline = json.loads(Path("docs/evidence/conformance-baseline.json").read_text(encoding="utf-8"))
pin = (baseline.get("snapshot") or {}).get("git_sha")
assert pin, "the conformance baseline carries no snapshot git_sha"
assert (receipt.get("snapshot") or {}).get("git_sha") == pin, (receipt.get("snapshot"), pin)
assert len(str(receipt.get("source_sha") or "")) == 40, receipt.get("source_sha")
runs = receipt.get("runs") or []
keys = []
for run in runs:
    assert (run.get("status") == "passed") == (run.get("exit") == 0), run
    keys.extend(run.get("scenario_keys") or [])
manifest = tomllib.loads(Path("acceptance/programme/T0.toml").read_text(encoding="utf-8"))
expected = [row["id"] for row in manifest.get("scenario") or []]
assert len(expected) == 15, expected
assert sorted(keys) == sorted(expected), sorted(set(keys) ^ set(expected))
PY
  then
    ok "T0C.1 the T0 scenario-runs receipt records a run of each of the 15 declared scenarios at the snapshot pin"
  else
    bad "T0C.1 the T0 scenario-runs receipt is missing or does not record exactly the 15 declared scenarios at the snapshot pin; re-record it with scripts/ci/scenario_runs.py"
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
declared = [row["id"] for row in manifest.get("scenario") or []]
assert len(declared) == 15, declared
receipt = json.loads(Path("docs/evidence/rework/T0/scenario-runs.json").read_text(encoding="utf-8"))
passed = {}
for run in receipt.get("runs") or []:
    for sid in run.get("scenario_keys") or []:
        passed[sid] = run.get("status") == "passed" and run.get("exit") == 0
planned = [sid for node in work_packages for sid in node.get("scenarios") or []]
assert sorted(planned) == sorted(declared), sorted(set(planned) ^ set(declared))
for node in work_packages:
    missing = [sid for sid in node["scenarios"] if sid not in passed]
    assert not missing, (node["id"], "no recorded run", missing)
    measured = "pass" if all(passed[sid] for sid in node["scenarios"]) else "fail"
    assert node["evidence"]["result"] == measured, (node["id"], measured)
    assert node["status"] != "accepted" or measured == "pass", (node["id"], measured)
PY
  then
    ok "T0C.2 the four T0 work packages (WP0-WP3) divide the 15 declared scenarios and record the result of their runs"
  else
    bad "T0C.2 a T0 work package is missing from the A3 plan or its scenarios or result differ from the manifest and the receipt"
  fi
fi

if wants T0C.3; then
  t0c3=1
  if ! python3 -I - <<'PY'
import json
import sys

rules = json.load(open("governance/conformance.json", encoding="utf-8"))["rules"]
coverage = json.load(open("governance/standards-coverage.json", encoding="utf-8"))["entries"]
for rule in ("duplicate_work_package_pr", "task_pr_forbidden", "work_package_pr_missing"):
    assert rule in rules, f"missing conformance rule {rule}"
    assert rule in coverage, f"missing standards coverage entry {rule}"
sys.exit(0)
PY
  then
    t0c3=0; bad "T0C.3 a work-package lineage drift rule or coverage entry is missing"
  fi
  [ "$t0c3" -eq 1 ] && ok "T0C.3 the three work-package lineage drift rules are declared in the conformance standard and its coverage register"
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
