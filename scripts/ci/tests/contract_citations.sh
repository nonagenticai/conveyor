#!/usr/bin/env bash
# contract_citations.sh — static citation checks for the #4678 governance-document corrections.
#
#   bash scripts/ci/tests/contract_citations.sh CONF.1
#   bash scripts/ci/tests/contract_citations.sh CONF.2
#   bash scripts/ci/tests/contract_citations.sh CONF.4
#
# Reads committed files only: the migration headings and CREATE TABLE lines, the capability model,
# the service catalogue, the A2 trace matrix, the T9/T19/T10 plan records and docs/SPEC_V2.md.
# No network, no database, no compile.
#
# @verify=CONF.1 the meeting rows are created by 0065_meetings.sql (T19) and the architecture rows by 0054_architecture.sql (T9)
# @verify=CONF.2 the benefit rows are attributed to 0044_plan_spine.sql (T1) and 0136 is the T10 extension
# @verify=CONF.4 the T9 row in SPEC_V2 §12 names the H-review outcome as a change or kata candidate
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  CONF.1 | CONF.2 | CONF.4) ;;
  *)
    echo "usage: bash scripts/ci/tests/contract_citations.sh CONF.1|CONF.2|CONF.4" >&2
    exit 2
    ;;
esac

python3 -I - "$only" "$ROOT" <<'PY'
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

scenario, root_arg = sys.argv[1], sys.argv[2]
ROOT = Path(root_arg)
errors: list[str] = []


def check(condition: bool, message: str) -> None:
    if not condition:
        errors.append(message)


def read(rel: str) -> str:
    path = ROOT / rel
    if not path.is_file():
        errors.append(f"missing file {rel}")
        return ""
    return path.read_text(encoding="utf-8")


def row_with(text: str, token: str) -> str:
    for line in text.splitlines():
        if token in line:
            return line
    return ""


def load_matrix() -> dict:
    raw = read("docs/plans/architecture/a2-trace-matrix.json")
    if not raw:
        return {}
    try:
        return json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"a2-trace-matrix.json is not valid JSON: {exc}")
        return {}


def owner_entry(matrix: dict, subject: str) -> dict:
    for entry in matrix.get("owners") or []:
        if isinstance(entry, dict) and entry.get("subject") == subject:
            return entry
    return {}


if scenario == "CONF.1":
    mig_0054 = read("migrations/0054_architecture.sql")
    mig_0065 = read("migrations/0065_meetings.sql")
    check("T9:" in mig_0054.splitlines()[0] if mig_0054 else False,
          "migrations/0054_architecture.sql is not headed T9")
    check("T19:" in mig_0065.splitlines()[0] if mig_0065 else False,
          "migrations/0065_meetings.sql is not headed T19")
    for table in ("meeting_type", "meeting", "meeting_agenda_item", "meeting_attendance", "meeting_position"):
        check(re.search(rf"CREATE TABLE\s+{table}\b", mig_0065) is not None,
              f"migrations/0065_meetings.sql does not create {table}")
        check(re.search(rf"CREATE TABLE\s+{table}\b", mig_0054) is None,
              f"migrations/0054_architecture.sql creates {table}")
    for table in ("architecture_artifact", "architecture_contract", "governance_body"):
        check(re.search(rf"CREATE TABLE\s+{table}\b", mig_0054) is not None,
              f"migrations/0054_architecture.sql does not create {table}")

    model = read("docs/plans/architecture/capability-model.md")
    rd06 = row_with(model, "| **R-D06** |")
    check(rd06 != "", "capability-model.md has no R-D06 row")
    for needle in (
        "0054_architecture.sql", "T9", "0065_meetings.sql", "T19",
        "architecture_artifact", "architecture_contract", "governance_body",
        "meeting_type", "meeting", "meeting_agenda_item", "meeting_attendance", "meeting_position",
    ):
        check(needle in rd06, f"capability-model.md R-D06 row lacks {needle!r}")
    check("`governance_body`, `meeting`" not in model,
          "capability-model.md still lists meeting as an architecture row under R-D06")

    catalogue = read("docs/plans/architecture/service-catalogue.md")
    rd06_cat = row_with(catalogue, "| R-D06 |")
    check(rd06_cat != "", "service-catalogue.md has no R-D06 row")
    for needle in ("0054_architecture.sql", "T9", "0065_meetings.sql", "T19"):
        check(needle in rd06_cat, f"service-catalogue.md R-D06 row lacks {needle!r}")

    matrix = load_matrix()
    entry = owner_entry(matrix, "R-D06")
    note = str(entry.get("note") or "")
    check(entry.get("owner_project") == "T9", "a2-trace-matrix.json R-D06 owner_project is not T9")
    for needle in ("0054_architecture.sql", "T9", "0065_meetings.sql", "T19", "meeting_type", "meeting"):
        check(needle in note, f"a2-trace-matrix.json R-D06 note lacks {needle!r}")

    t9_plan = read("docs/plans/T9-architecture-capability.md")
    for needle in ("0054_architecture.sql", "T9", "0065_meetings.sql", "T19", "meeting_type"):
        check(needle in t9_plan, f"T9-architecture-capability.md lacks {needle!r}")
    t19_plan = read("docs/plans/T19-decision-forums.md")
    for needle in ("0054_architecture.sql", "T9", "0065_meetings.sql", "T19", "meeting_type"):
        check(needle in t19_plan, f"T19-decision-forums.md lacks {needle!r}")

elif scenario == "CONF.2":
    mig_0044 = read("migrations/0044_plan_spine.sql")
    mig_0136 = read("migrations/0136_benefit_plan_structures.sql")
    check("T1:" in mig_0044.splitlines()[0] if mig_0044 else False,
          "migrations/0044_plan_spine.sql is not headed T1")
    check("#1591 (T10" in mig_0136 or "T10" in mig_0136.splitlines()[0], 
          "migrations/0136_benefit_plan_structures.sql does not name T10")
    for table in ("benefit_profile", "benefit_link", "benefit_transition"):
        check(re.search(rf"CREATE TABLE\s+{table}\b", mig_0044) is not None,
              f"migrations/0044_plan_spine.sql does not create {table}")
        check(re.search(rf"CREATE TABLE\s+{table}\b", mig_0136) is None,
              f"migrations/0136_benefit_plan_structures.sql creates {table}")
    for table in ("governed_asset_benefit_binding", "benefit_dependency"):
        check(re.search(rf"CREATE TABLE\s+{table}\b", mig_0136) is not None,
              f"migrations/0136_benefit_plan_structures.sql does not create {table}")

    model = read("docs/plans/architecture/capability-model.md")
    rd05 = row_with(model, "| **R-D05** |")
    check(rd05 != "", "capability-model.md has no R-D05 row")
    for needle in (
        "0044_plan_spine.sql", "T1", "benefit_profile", "benefit_link", "benefit_transition",
        "0136_benefit_plan_structures.sql", "T10", "governed_asset_benefit_binding", "benefit_dependency",
    ):
        check(needle in rd05, f"capability-model.md R-D05 row lacks {needle!r}")

    catalogue = read("docs/plans/architecture/service-catalogue.md")
    rd05_cat = row_with(catalogue, "| R-D05 |")
    check(rd05_cat != "", "service-catalogue.md has no R-D05 row")
    for needle in ("0044_plan_spine.sql", "T1", "0136_benefit_plan_structures.sql", "T10"):
        check(needle in rd05_cat, f"service-catalogue.md R-D05 row lacks {needle!r}")

    matrix = load_matrix()
    entry = owner_entry(matrix, "R-D05")
    note = str(entry.get("note") or "")
    check(entry.get("owner_project") == "T10", "a2-trace-matrix.json R-D05 owner_project is not T10")
    for needle in (
        "0044_plan_spine.sql", "T1", "0136_benefit_plan_structures.sql", "T10",
        "benefit_profile", "benefit_link", "benefit_transition",
        "governed_asset_benefit_binding", "benefit_dependency",
    ):
        check(needle in note, f"a2-trace-matrix.json R-D05 note lacks {needle!r}")

    t10_plan = read("docs/plans/T10/evidence.md")
    for needle in (
        "0044_plan_spine.sql", "T1", "benefit_profile", "benefit_link", "benefit_transition",
        "0136_benefit_plan_structures.sql", "T10", "governed_asset_benefit_binding", "benefit_dependency",
    ):
        check(needle in t10_plan, f"T10/evidence.md lacks {needle!r}")

elif scenario == "CONF.4":
    spec = read("docs/SPEC_V2.md")
    t9_row = row_with(spec, "| **T9** |")
    check(t9_row != "", "docs/SPEC_V2.md has no T9 §12 row")
    check(re.search(r"an H review produces exactly one (?:change|change request) or kata candidate", t9_row) is not None,
          "docs/SPEC_V2.md T9 row does not say the H review produces exactly one change or kata candidate")
    check(re.search(r"change or kata(?! candidate)", t9_row) is None,
          "docs/SPEC_V2.md T9 row still says 'change or kata' without 'candidate'")
    phase_h = row_with(spec, "**H — Change management**")
    check("kata candidate" in phase_h, "docs/SPEC_V2.md §8.1 phase-H row does not name a kata candidate")
    d63 = row_with(spec, "| **D63** |")
    check("kata candidate" in d63, "docs/SPEC_V2.md D63 row does not name a kata candidate")
    t9_plan = read("docs/plans/T9-architecture-capability.md")
    flat = " ".join(t9_plan.split())
    check(re.search(r"an H review produces exactly one (?:change|change request) or kata candidate", flat) is not None,
          "T9-architecture-capability.md gate does not name a kata candidate")

if errors:
    for message in errors:
        print(f"FAIL: {message}", file=sys.stderr)
    sys.exit(1)

summary = {
    "CONF.1": "meeting rows cite 0065_meetings.sql (T19); architecture rows cite 0054_architecture.sql (T9)",
    "CONF.2": "benefit rows cite 0044_plan_spine.sql (T1); 0136_benefit_plan_structures.sql is the T10 extension",
    "CONF.4": "docs/SPEC_V2.md §12 T9 names the H-review outcome as a change or kata candidate",
}[scenario]
print(f"ok: {scenario} — {summary}")
PY
