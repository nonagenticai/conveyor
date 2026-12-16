#!/usr/bin/env python3
"""The M0 programme-registration gate as an executable instrument.

`acceptance/programme/M0.toml` declares the gate:

    the definition set is published and adopted at the tranche-14 review; no M1–M7 unit is
    claimed before it; the M0 definition-set registration is executable through its named
    acceptance scenarios

This script binds every clause of that gate to the named files, seed rows and acceptance
scenarios in the repository that prove it.

Modes:
  --self-test  assert every manifest gate clause maps to named existing records and scenarios,
               the seed carries the declared M0 gate, and the manifest binds this check (no
               cargo, no network, no build).

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "M0.toml"
CHECK_ID = "M0-definition-set-gate"
TEST_SCRIPT = "scripts/ci/tests/merqi_m0_registration.sh"

#: the manifest gate, clause by clause, and the records that prove each one.
CLAUSES: dict[str, dict[str, list]] = {
    "the definition set is published and adopted at the tranche-14 review": {
        "records": [
            "docs/plans/merqi/M0-programme-registration.md",
            "docs/plans/merqi/00-INDEX.md",
            "docs/plans/merqi/M0/mandate.md",
            "docs/plans/merqi/M0/programme-brief.md",
            "docs/plans/merqi/M0/blueprint-delta.md",
            "docs/plans/merqi/M0/projects-dossier.md",
            "docs/plans/merqi/M0/governance.md",
            "docs/plans/merqi/M0/stakeholders.md",
            "docs/plans/merqi/M0/reuse-and-dependency-map.md",
            "docs/plans/merqi/M0/as-is-evidence-register.md",
            "docs/plans/merqi/M0/analysis-plan.md",
            "docs/plans/merqi/M0/session-playbook.md",
            "docs/plans/merqi/M0/decisions/DECISION-REGISTER.md",
            "docs/plans/merqi/M0/decisions/D1-gemba-marketing-sales-placement.md",
            "docs/plans/merqi/M0/decisions/D2-w2v-scope.md",
            "docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md",
            "docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md",
            "docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md",
            "docs/plans/merqi/M0/decisions/D6-design-first-delivery.md",
            "docs/plans/merqi/M0/decisions/D7-content-capability-scope.md",
            "docs/plans/merqi/M0/decisions/D8-three-content-projects.md",
            "docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md",
            "docs/plans/merqi/M0/briefs/M1-as-is-analysis.md",
            "docs/plans/merqi/M0/briefs/M2-target-architecture.md",
            "docs/plans/merqi/M0/briefs/M3-sales-capability.md",
            "docs/plans/merqi/M0/briefs/M4-marketing-capability.md",
            "docs/plans/merqi/M0/briefs/M5A-content-creation.md",
            "docs/plans/merqi/M0/briefs/M5B-content-analysis.md",
            "docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md",
            "docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md",
            "docs/plans/merqi/M0/briefs/M7-cutover-decommission.md",
        ],
        "markers": [
            ("docs/plans/merqi/M0-programme-registration.md", "Programme project:"),
            ("docs/plans/merqi/M0/governance.md", "check-modelling-skills"),
            ("docs/plans/merqi/M0/decisions/DECISION-REGISTER.md", "D1 — Gemba placement"),
        ],
    },
    "no M1–M7 unit is claimed before it": {
        "records": [
            "seed/programme.json",
            "seed/programme-definition.json",
        ],
        "tests": [
            (TEST_SCRIPT, "merqi-m0-seed-row"),
            (TEST_SCRIPT, "merqi-m0-tranches"),
            (TEST_SCRIPT, "merqi-m0-seed-counts"),
        ],
    },
    "the M0 definition-set registration is executable through its named acceptance scenarios": {
        "records": [TEST_SCRIPT],
        "tests": [
            (TEST_SCRIPT, "merqi-m0-pack"),
            (TEST_SCRIPT, "merqi-m0-doctrine"),
            (TEST_SCRIPT, "merqi-m0-produce-evidence"),
            (TEST_SCRIPT, "merqi-m0-seed-row"),
            (TEST_SCRIPT, "merqi-m0-tranches"),
            (TEST_SCRIPT, "merqi-m0-seed-counts"),
            (TEST_SCRIPT, "merqi-m0-standard"),
            (TEST_SCRIPT, "merqi-m0-outputs"),
            (TEST_SCRIPT, "merqi-m0-index"),
            (TEST_SCRIPT, "merqi-m0-build"),
        ],
    },
}

M0_GATE = (
    "the definition set is published and adopted at the tranche-14 review; "
    "no M1–M7 unit is claimed before it"
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"m0-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"m0-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def shell_scenarios(source: str) -> set[str]:
    """The scenario ids a shell acceptance script declares as `run <id> ...`."""
    return set(re.findall(r"(?m)^run\s+([A-Za-z0-9_-]+)\s", source))


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"m0-gate: {message}")


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(project.get("key") == "M0", "the manifest does not declare key M0")
    clauses = manifest_clauses()
    require(
        clauses == list(CLAUSES),
        f"the manifest gate clauses do not match this check's map: {clauses!r}",
    )
    check_ids = {str(row.get("id")) for row in declared.get("check", [])}
    require(CHECK_ID in check_ids, f"the manifest has no check row {CHECK_ID!r}")
    require(
        CHECK_ID in (project.get("gate_checks") or []),
        f"gate_checks does not name {CHECK_ID!r}",
    )
    for clause, evidence in CLAUSES.items():
        for relative in evidence.get("records", []):
            path = ROOT / relative
            require(path.is_file(), f"clause {clause!r}: record {relative} is missing")
        for relative, marker in evidence.get("markers", []):
            text = read_text(ROOT / relative)
            require(marker in text, f"{relative} lacks {marker!r}")
        for relative, scenario in evidence.get("tests", []):
            text = read_text(ROOT / relative)
            if relative.endswith(".rs"):
                require(
                    re.search(rf"(?m)^\s*(?:async\s+)?fn\s+{re.escape(scenario)}\b", text)
                    is not None,
                    f"{relative} defines no test {scenario!r}",
                )
            else:
                require(
                    scenario in shell_scenarios(text),
                    f"{relative} declares no scenario {scenario!r}",
                )

    programme = json.loads(read_text(ROOT / "seed" / "programme.json"))
    rows = {str(row.get("key")): row for row in programme.get("projects", [])}
    require("M0" in rows, "seed/programme.json carries no M0 row")
    meta = rows["M0"].get("meta") or {}
    require(
        meta.get("gate") == M0_GATE,
        f"the M0 row's meta.gate is {meta.get('gate')!r}, expected the declared gate",
    )
    require(str(meta.get("plan", "")).startswith("docs/plans/merqi/"), "M0 meta.plan is not a merqi plan")
    require(meta.get("tranche") == 14, "M0 is not placed in tranche 14")
    for key, row in rows.items():
        if not key.startswith("M"):
            continue
        row_meta = row.get("meta") or {}
        plan = str(row_meta.get("plan") or "")
        require(plan, f"{key} carries no meta.plan")
        require(
            (ROOT / plan).is_file(),
            f"{key} names a plan that does not exist: {plan}",
        )
        require(
            isinstance(row_meta.get("tranche"), int),
            f"{key} carries no numeric tranche",
        )
    definition = json.loads(read_text(ROOT / "seed" / "programme-definition.json"))
    numbers = {int(t.get("number")) for t in definition.get("tranches", []) if t.get("number") is not None}
    require(14 in numbers, "seed/programme-definition.json carries no tranche 14")
    print(
        f"ok: M0 definition-set gate — {len(clauses)} clauses, "
        f"{sum(len(v.get('tests', [])) for v in CLAUSES.values())} named scenarios"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.self_test:
        parser.error("choose --self-test")
    self_test()
    return 0


if __name__ == "__main__":
    sys.exit(main())
