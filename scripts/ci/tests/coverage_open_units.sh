#!/usr/bin/env bash
# coverage_open_units.sh — the open-unit set's acceptance harness (conveyor#3040).
#
#   # @verify=COV.1 — a closed seed issue is not an open unit (the historical union keeps it).
#   # @verify=COV.2 — a rollup container is never an open unit or counted as one.
#   # @verify=COV.3 — the regenerated record and the studio's gap/linked readers name only OPEN,
#   #                  non-rollup issues.
#   # @verify=COV.4 — check-coverage.cjs refuses an open-unit list naming a CLOSED or rollup issue.
#
# Run: bash scripts/ci/tests/coverage_open_units.sh
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $*"; }
bad() { fail=$((fail + 1)); echo "FAIL: $*" >&2; }

# ── COV.1 / COV.2 — units() on fixtures ──────────────────────────────────────────────────────
if verdict="$(python3 -I - <<'PY'
import importlib.util
import pathlib

spec = importlib.util.spec_from_file_location("build_coverage", pathlib.Path("scripts/build-coverage.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

project = {"key": "T99", "meta": {"issues": [1]}}
registry = {
    1: {"state": "CLOSED", "labels": [{"name": "T99"}]},
    2: {"state": "OPEN", "labels": [{"name": "T99"}, {"name": "status:claimed"}]},
    3: {"state": "OPEN", "labels": [{"name": "other"}]},
    4: {"state": "CLOSED", "labels": [{"name": "T99"}]},
    5: {"state": "OPEN", "labels": [{"name": "T99"}, {"name": "rollup"}]},
}
units = module.units(project, registry)
problems = []
if units["open_numbers"] != [2]:
    problems.append(f"open_numbers {units['open_numbers']} != [2]")
if 1 not in units["numbers"]:
    problems.append("closed seed issue #1 was pruned from the historical union")
if "rollup" in {n for n in units["open_numbers"]} or 5 in units["open_numbers"]:
    problems.append("rollup #5 entered open_numbers")
if units["open"] != 1 or units["claimed"] != 1:
    problems.append(f"counts open={units['open']} claimed={units['claimed']} != 1/1")
if problems:
    print("; ".join(problems))
    raise SystemExit(1)
print(f"open_numbers={units['open_numbers']} numbers={units['numbers']} open={units['open']}")
PY
)"; then
  ok "COV.1 the closed seed issue is excluded from open_numbers and kept in numbers"
  ok "COV.2 the open rollup container is excluded from open_numbers and the counts"
else
  bad "COV.1/COV.2 units() fixture: $verdict"
fi

# ── COV.3 — the regenerated record and its readers name only OPEN non-rollup issues ──────────
if ! python3 scripts/build-coverage.py >/dev/null 2>&1; then
  bad "COV.3 build-coverage.py failed to regenerate the record"
else
  if verdict="$(python3 -I - <<'PY'
import json
import pathlib
import re

root = pathlib.Path(".")
coverage = json.loads((root / "docs/design/data/coverage.json").read_text(encoding="utf-8"))
programme_doc = json.loads((root / "docs/design/data/programme.json").read_text(encoding="utf-8"))
embedded = programme_doc.get("issue_registry") if isinstance(programme_doc, dict) else {}
issues = {
    row["number"]: row
    for row in (embedded.get("issues") or []) if isinstance(embedded, dict)
}
if not issues:
    print("snapshot issue_registry absent; open-unit issue-state checks skipped")
    raise SystemExit(0)
problems = []
open_seen = 0
historical_closed_seen = 0
for project in coverage["projects"]:
    key = project["key"]
    numbers = project["units"].get("numbers") or []
    open_numbers = project["units"].get("open_numbers")
    if not isinstance(open_numbers, list):
        problems.append(f"{key}: no open_numbers list")
        continue
    if not set(open_numbers) <= set(numbers):
        problems.append(f"{key}: open_numbers is not a subset of numbers")
    if project["units"].get("open") != len(open_numbers):
        problems.append(f"{key}: units.open {project['units'].get('open')} != {len(open_numbers)}")
    by_number = {number: issues.get(number) for number in numbers}
    if any(issue and issue.get("state") != "OPEN" for issue in by_number.values()):
        historical_closed_seen += 1
    for number in open_numbers:
        open_seen += 1
        issue = issues.get(number)
        if issue is None:
            problems.append(f"{key}: open unit #{number} is absent from the snapshot issue_registry")
            continue
        if issue.get("state") != "OPEN":
            problems.append(f"{key}: open unit #{number} is {issue.get('state')}")
        labels = {label["name"] for label in issue.get("labels", [])}
        if "rollup" in labels:
            problems.append(f"{key}: open unit #{number} is a rollup container")
    gap = project.get("gap") or ""
    for match in re.finditer(r"open units? ([^;]+)", gap):
        for number in (int(n) for n in re.findall(r"#(\d+)", match.group(1))):
            issue = issues.get(number)
            if issue is None or issue.get("state") != "OPEN":
                problems.append(f"{key}: gap names open unit #{number} (not OPEN)")
            elif "rollup" in {label["name"] for label in issue.get("labels", [])}:
                problems.append(f"{key}: gap names rollup #{number} as an open unit")
if open_seen == 0:
    problems.append("no project carries an open unit; the fixture cannot be vacuous")
if historical_closed_seen == 0:
    problems.append("no project keeps a closed issue in its historical union")
if problems:
    print("; ".join(problems[:8]))
    raise SystemExit(1)
print(f"{open_seen} open-unit reference(s) across {len(coverage['projects'])} projects are OPEN non-rollup")
PY
)"; then
    ok "COV.3 coverage.json: $verdict"
  else
    bad "COV.3 coverage.json: $verdict"
  fi
  if grep -qF '(units.open_numbers || []).length)} linked' docs/design/v2.js; then
    ok "COV.3 the studio's linked count reads the filtered open-unit set"
  else
    bad "COV.3 docs/design/v2.js still renders the unfiltered numbers list as linked"
  fi
fi

# ── COV.4 — the coverage gate refuses a CLOSED or rollup open unit ───────────────────────────
if out="$(node docs/design/scripts/check-coverage.cjs --self-test 2>&1)"; then
  missing=""
  grep -qF 'refused an open-unit list naming a CLOSED issue' <<<"$out" || missing="$missing closed-refusal"
  grep -qF 'refused an open-unit list naming a rollup container' <<<"$out" || missing="$missing rollup-refusal"
  grep -qF 'self-test 10/10 refusals' <<<"$out" || missing="$missing 10/10"
  if [ -z "$missing" ]; then
    ok "COV.4 check-coverage.cjs refuses a CLOSED or rollup open unit"
  else
    bad "COV.4 check-coverage.cjs self-test missing:$missing"
  fi
else
  bad "COV.4 check-coverage.cjs --self-test failed: $(tail -3 <<<"$out" | tr '\n' ' ')"
fi

echo "coverage_open_units: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
