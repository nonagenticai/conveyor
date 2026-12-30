#!/usr/bin/env bash
# T0 project completion — the consolidated delivery harness for project 19 (T0).
#
# @verify=T0C.1 the T0 scenario-runs receipt records a run of exactly the 21 declared scenarios at the snapshot pin, and names every one that did not pass; the scope gate decides about passes
# @verify=T0C.2 the four T0 work packages in the A3 plan divide the declared scenarios, and each records the result its runs have in the receipt; it names every scenario that did not pass, and an accepted package needs a pass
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

# T0C.1 and T0C.2 accept a complete receipt whose runs failed, because the scope gate decides about
# passes. Their ok line therefore names every scenario that did not pass. The control runs first, on
# receipts made in memory, and fails if the line hides one.
receipt_check() {
  python3 -I - "$1" <<'PY'
import copy
import json
import sys
import tomllib
from pathlib import Path

ONLY = sys.argv[1]


def read(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


plan = read("docs/plans/architecture/a3-remediation-plan.json")
manifest = tomllib.loads(Path("acceptance/programme/T0.toml").read_text(encoding="utf-8"))
declared = [row["id"] for row in manifest.get("scenario") or []]
pin = (read("docs/evidence/conformance-baseline.json").get("snapshot") or {}).get("git_sha")
project = next(p for p in plan["projects"] if p.get("key") == "T0")
packages = [
    n for n in plan["wbs_nodes"]
    if n.get("kind") == "work_package" and n.get("project_id") == project["id"]
]


def verdicts(receipt):
    """{scenario id: whether its run passed}; refuses a run that contradicts itself or repeats an id."""
    passed = {}
    for run in receipt.get("runs") or []:
        assert (run.get("status") == "passed") == (run.get("exit") == 0), run
        for sid in run.get("scenario_keys") or []:
            assert sid not in passed, f"{sid} is recorded twice"
            passed[sid] = run.get("status") == "passed"
    return passed


def summary(passed):
    unproven = [sid for sid in declared if not passed[sid]]
    if not unproven:
        return f"all {len(declared)} passed"
    return (
        f"{len(declared) - len(unproven)} of {len(declared)} passed; T0 IS NOT PROVEN, these did "
        f"not pass: {', '.join(unproven)}"
    )


def t0c1(receipt, _packages):
    assert receipt.get("schema") == "scenario-runs/v1", receipt.get("schema")
    assert receipt.get("project") == "T0", receipt.get("project")
    assert pin, "the conformance baseline carries no snapshot git_sha"
    snapshot = (receipt.get("snapshot") or {}).get("git_sha")
    assert snapshot == pin, f"the receipt is for snapshot {snapshot}, not {pin}"
    assert len(str(receipt.get("source_sha") or "")) == 40, receipt.get("source_sha")
    assert len(declared) == 21, declared
    passed = verdicts(receipt)
    differ = sorted(set(passed) ^ set(declared))
    assert not differ, f"recorded and declared scenarios differ: {', '.join(differ)}"
    return f"the T0 receipt records a run of each declared scenario at the snapshot pin; {summary(passed)}"


def t0c2(receipt, nodes):
    assert len(nodes) == 4, [node.get("id") for node in nodes]
    passed = verdicts(receipt)
    planned = [sid for node in nodes for sid in node.get("scenarios") or []]
    assert sorted(planned) == sorted(declared), sorted(set(planned) ^ set(declared))
    for node in nodes:
        missing = [sid for sid in node["scenarios"] if sid not in passed]
        assert not missing, f"{node['id']}: no recorded run of {', '.join(missing)}"
        measured = "pass" if all(passed[sid] for sid in node["scenarios"]) else "fail"
        assert node["evidence"]["result"] == measured, f"{node['id']}: the runs say {measured}"
        assert node["status"] != "accepted" or measured == "pass", f"{node['id']}: accepted, not passed"
    return f"the four T0 work packages divide the declared scenarios and record their runs' result; {summary(passed)}"


def control(check):
    """The ok line names exactly the scenarios that did not pass; a missing run is refused."""
    for failing in ([], declared[-1:], declared[1:], declared):
        receipt = {
            "schema": "scenario-runs/v1", "project": "T0", "source_sha": "c" * 40,
            "snapshot": {"git_sha": pin},
            "runs": [
                {"status": "failed" if sid in failing else "passed", "exit": int(sid in failing),
                 "scenario_keys": [sid]} for sid in declared
            ],
        }
        nodes = copy.deepcopy(packages)
        for node in nodes:
            node["status"] = "open"
            node["evidence"]["result"] = "fail" if set(node["scenarios"]) & set(failing) else "pass"
        line = check(receipt, nodes)
        _, _, named = line.partition("T0 IS NOT PROVEN, these did not pass: ")
        assert named == ", ".join(failing), f"control: {failing} failed, the line says {line!r}"
        receipt["runs"].pop()
        try:
            check(receipt, nodes)
        except AssertionError:
            continue
        raise AssertionError("control: a receipt without one run was accepted")


try:
    check = {"T0C.1": t0c1, "T0C.2": t0c2}[ONLY]
    control(check)
    print(f"ok: {ONLY} {check(read('docs/evidence/rework/T0/scenario-runs.json'), packages)}")
except (AssertionError, OSError, KeyError, TypeError, ValueError) as error:
    print(f"FAIL: {ONLY} {type(error).__name__}: {error}", file=sys.stderr)
    raise SystemExit(1)
PY
}
for id in T0C.1 T0C.2; do
  if wants "$id"; then receipt_check "$id" || fail=1; fi
done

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
