#!/usr/bin/env bash
# Conformance fixture for the #4258 orphan-sweep batch: one batch head carries the four
# orphaned stale-worktree deliverables (#3736 sequencing conformance rules, the lineage
# soundness audit, the project-board sync retry/resume and the issue-wp assignment reports),
# the two offline member harnesses pass and the offline early gate passes.
#   @verify=ORPH.1 the batch head carries every script, harness, document and report of the four orphan branches
#   @verify=ORPH.2 the two offline member harnesses pass at the batch head
#   @verify=ORPH.3 the offline early gate passes at the batch head
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/orphan_sweep_batch.sh [ORPH.1|ORPH.2|ORPH.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|ORPH.1|ORPH.2|ORPH.3) ;;
  *) echo "orphan_sweep_batch.sh: unknown scenario $only (want ORPH.1|ORPH.2|ORPH.3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

need_file() { # need_file <scenario> <path>
  local sc="$1" f="$2"
  if [ ! -s "$f" ]; then bad "$sc $f is missing or empty"; fi
}
need_text() { # need_text <scenario> <file> <needle>
  local sc="$1" f="$2" needle="$3"
  if [ ! -f "$f" ]; then bad "$sc $f is missing"; return; fi
  grep -qF -- "$needle" "$f" || bad "$sc $f does not contain: $needle"
}

# --------------------------------------------------------------------------- ORPH.1
if wants ORPH.1; then
  # #3736 — sequencing conformance rules: the harness, the seven rules in the audit, the
  # standard and the coverage, and closed no longer authorising delivery.
  need_file ORPH.1 scripts/ci/tests/sequencing_conformance.sh
  for rule in \
    tranche_closed_with_open_projects \
    tranche_authorised_without_review \
    project_started_before_prerequisite_done \
    wbs_accepted_without_verified_dod \
    work_package_missing \
    work_package_dor_unmet \
    scenario_unverified; do
    need_text ORPH.1 scripts/audit-programme-conformance.py "$rule"
  done
  if ! python3 -I - <<'PY'
import json
import sys
from pathlib import Path

standard = json.loads(Path("governance/conformance.json").read_text(encoding="utf-8"))
coverage = json.loads(Path("governance/standards-coverage.json").read_text(encoding="utf-8"))
states = standard.get("programme", {}).get("tranche_states_authorising_delivery", [])
expected = {
    "tranche_closed_with_open_projects": "P0",
    "tranche_authorised_without_review": "P0",
    "project_started_before_prerequisite_done": "P1",
    "wbs_accepted_without_verified_dod": "P0",
    "work_package_missing": "P1",
    "work_package_dor_unmet": "P1",
    "scenario_unverified": "P1",
}
problems = []
if "closed" in states:
    problems.append(f"closed still authorises delivery: {states}")
for rule, severity in expected.items():
    row = standard.get("rules", {}).get(rule)
    if not isinstance(row, dict):
        problems.append(f"rule {rule} is missing from governance/conformance.json")
        continue
    if row.get("severity") != severity:
        problems.append(f"rule {rule} is {row.get('severity')!r}, expected {severity}")
    if rule not in coverage.get("entries", {}):
        problems.append(f"rule {rule} has no standards-coverage entry")
if problems:
    for problem in problems:
        print(f"ORPH.1 {problem}", file=sys.stderr)
    sys.exit(1)
PY
  then
    bad "ORPH.1 the sequencing conformance rules are incomplete in the governance records"
  fi

  # Lineage soundness audit — the independent 2026-12-27 report.
  need_file ORPH.1 docs/evidence/lineage/lineage-soundness-audit-2026-12-27.md
  need_text ORPH.1 docs/evidence/lineage/lineage-soundness-audit-2026-12-27.md "Lineage soundness audit"

  # Project-board sync retry/resume — the retry constants and draft-title resume, harness
  # PB.10/PB.11 and the layout doc harness range.
  need_text ORPH.1 scripts/ci/project_board.py "GH_RETRY_ATTEMPTS"
  need_text ORPH.1 scripts/ci/project_board.py "by_draft_title"
  need_text ORPH.1 scripts/ci/tests/project_board.sh "PB.10"
  need_text ORPH.1 scripts/ci/tests/project_board.sh "PB.11"
  need_text ORPH.1 docs/plans/project-board-layout.md "PB.1–PB.11"

  # Issue-work-package assignment — both scripts and both recorded reports, valid JSON and
  # valid Python.
  need_file ORPH.1 scripts/ci/issue_wp_assignment.py
  need_file ORPH.1 scripts/ci/issue_wp_assignment_part2.py
  need_file ORPH.1 docs/evidence/lineage/issue-wp-assignment-2026-12-27.json
  need_file ORPH.1 docs/evidence/lineage/issue-wp-assignment-2026-12-27-part2.json
  if ! python3 -I - <<'PY'
import ast
import json
import sys
from pathlib import Path

for script in ("scripts/ci/issue_wp_assignment.py", "scripts/ci/issue_wp_assignment_part2.py"):
    try:
        ast.parse(Path(script).read_text(encoding="utf-8"))
    except SyntaxError as error:
        print(f"ORPH.1 {script} does not parse: {error}", file=sys.stderr)
        sys.exit(1)
for report in (
    "docs/evidence/lineage/issue-wp-assignment-2026-12-27.json",
    "docs/evidence/lineage/issue-wp-assignment-2026-12-27-part2.json",
):
    try:
        doc = json.loads(Path(report).read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        print(f"ORPH.1 {report} is not JSON: {error}", file=sys.stderr)
        sys.exit(1)
    if doc.get("schema") != "issue-wp-assignment/v1":
        print(f"ORPH.1 {report} schema is {doc.get('schema')!r}", file=sys.stderr)
        sys.exit(1)
    if not isinstance(doc.get("summary"), dict):
        print(f"ORPH.1 {report} carries no summary object", file=sys.stderr)
        sys.exit(1)
PY
  then
    bad "ORPH.1 the issue-wp assignment scripts or reports are not valid"
  fi

  # Migration versions stay unique and ordered.
  if ! python3 -I - <<'PY'
import re
import sys
from pathlib import Path

versions = {}
for path in sorted(Path("migrations").glob("*.sql")):
    match = re.match(r"^(\d{4})_", path.name)
    if not match:
        continue
    version = int(match.group(1))
    if version in versions:
        print(
            f"ORPH.1 migration version {version:04d} is used twice: "
            f"{versions[version]} and {path.name}",
            file=sys.stderr,
        )
        sys.exit(1)
    versions[version] = path.name
PY
  then
    bad "ORPH.1 the migration versions are not unique"
  fi
  [ "$fail" -eq 0 ] && ok "ORPH.1 the batch head carries every script, harness, document and report of the four orphan branches"
fi

# --------------------------------------------------------------------------- ORPH.2
if wants ORPH.2; then
  for h in sequencing_conformance.sh project_board.sh; do
    if ! out="$(bash "scripts/ci/tests/$h" 2>&1)"; then
      bad "ORPH.2 $h exited non-zero: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
      continue
    fi
    printf '%s\n' "$out" | grep -q '^ok: ' || bad "ORPH.2 $h printed no ok line"
  done
  [ "$fail" -eq 0 ] && ok "ORPH.2 the two offline member harnesses pass at the batch head"
fi

# --------------------------------------------------------------------------- ORPH.3
if wants ORPH.3; then
  if ! out="$(bash scripts/ci/early-gate.sh 2>&1)"; then
    bad "ORPH.3 early-gate.sh exited non-zero: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"
  fi
  [ "$fail" -eq 0 ] && ok "ORPH.3 the offline early gate passes at the batch head"
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
