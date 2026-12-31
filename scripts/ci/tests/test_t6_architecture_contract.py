#!/usr/bin/env python3
"""T6's architecture contract names what is built, and its scope baseline covers its work.

    python3 -I scripts/ci/tests/test_t6_architecture_contract.py
    python3 -I scripts/ci/tests/test_t6_architecture_contract.py --record <readback.json>

The first form checks the tree: AS-09, AS-29 and the T6 design against the action registry, the
migrations and the test sources, each with a planted violation.

The second form judges the live record from a read-only readback,
`{"contracts": <architecture.contracts_list>, "baselines": <baselines.list>, "wbs": <wbs.list>}`.
Exit 0 = the re-baselined contract is approved by someone other than its requester and the approved
scope baseline holds every T6 work package. Exit 1 names what is missing.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SERVICES = (
    "docs/plans/architecture/services/AS-09-delivery-project-record.md",
    "docs/plans/architecture/services/AS-29-development-execution.md",
)
DESIGN = "docs/plans/inception/T6/02-architecture-design.md"
# Two scenarios whose tests live in files that other projects' receipts pin by digest, so the
# scenario id is bound here and not in the file. This says where the proof is; it proves nothing.
BOUND = {
    "T6-WP0.5": "crates/actions/tests/plan_spine.rs::a_wbs_create_after_a_baseline_requires_an_approved_change",
    "T6-WP0.6": "crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design",
}
ACTION = re.compile(r"`((?:development_projects|dev)\.[a-z_]+)`")


def read(name: str) -> str:
    return (ROOT / name).read_text(encoding="utf-8")


def registered() -> set[str]:
    """The T6 action names in the served registry."""
    return set(re.findall(r'"((?:development_projects|dev)\.[a-z_]+)"', read("docs/design/data/actions.json")))


def drift(text: str, actions: set[str]) -> dict[str, list[str]]:
    named = set(ACTION.findall(text))
    return {"undeclared": sorted(actions - named), "unregistered": sorted(named - actions)}


def dangling(text: str) -> list[str]:
    """Tables and tests the design names that do not exist."""
    schema = "\n".join(path.read_text(encoding="utf-8") for path in (ROOT / "migrations").glob("*.sql"))
    rows = text[text.index("**Rows.**"):text.index("**Invariants.**")].split("Reused:")[0]
    missing = [
        table for table in re.findall(r"`([a-z]+(?:_[a-z]+)+)`", rows)
        if not re.search(rf"CREATE TABLE (IF NOT EXISTS )?{table}\b", schema)
    ]
    for source, name in re.findall(r"`(crates/[\w/]+\.rs)::(\w+)`", text):
        path = ROOT / source
        if not path.is_file() or not re.search(rf"\bfn {name}\(", path.read_text(encoding="utf-8")):
            missing.append(f"{source}::{name}")
    return missing


def unbound(bound: dict[str, str]) -> list[str]:
    """Scenarios whose named test is absent, is not a test, or is ignored."""
    missing = []
    for verify, target in bound.items():
        source, name = target.split("::")
        found = re.search(rf"((?:^#\[[^\n]*\]\n)+)^(?:async )?fn {name}\(", read(source), re.M)
        if not found or "test" not in found[1] or "#[ignore" in found[1]:
            missing.append(verify)
    return missing


def record_gaps(record: dict) -> list[str]:
    """What the live record still lacks for this work package."""
    gaps = []
    contracts = [
        row for row in record["contracts"]["items"]
        if row.get("title", "").startswith("Architecture contract") and not row.get("superseded_by_id")
    ]
    if not contracts:
        gaps.append("no re-baselined architecture contract")
    for row in contracts:
        if row.get("status") != "live" or not row.get("approved_by"):
            gaps.append(f"contract {row['id']} is {row.get('status')} with no approval")
        elif row["approved_by"] == row.get("requested_by"):
            gaps.append(f"contract {row['id']} was approved by its requester")
    scopes = [
        row for row in record["baselines"]["items"]
        if row.get("kind") == "scope" and row.get("approved_by")
    ]
    held = {
        node.get("id")
        for row in sorted(scopes, key=lambda row: row.get("taken_at") or row["id"])[-1:]
        for node in row["snapshot"].get("wbs", [])
    }
    for node in record["wbs"]["items"]:
        if node.get("kind") == "work_package" and node["id"] not in held:
            gaps.append(f"the approved scope baseline does not hold `{node['title']}`")
    return gaps


class ArchitectureContract(unittest.TestCase):
    # @verify=T6-WP0.1
    def test_the_service_contracts_declare_exactly_the_registered_actions(self) -> None:
        actions = registered()
        self.assertGreater(len(actions), 20, "the registry read found too few T6 actions")
        text = "".join(read(name) for name in SERVICES)
        self.assertEqual(drift(text, actions), {"undeclared": [], "unregistered": []})
        planted = drift(text.replace("`development_projects.pr_merge`", "`development_projects.land`"), actions)
        self.assertEqual(
            planted,
            {"undeclared": ["development_projects.pr_merge"], "unregistered": ["development_projects.land"]},
        )

    # @verify=T6-WP0.2
    def test_the_design_describes_what_is_built(self) -> None:
        text = read(DESIGN)
        self.assertEqual(drift(text, registered()), {"undeclared": [], "unregistered": []})
        self.assertEqual(dangling(text), [])
        self.assertNotIn("to create at #80", text)
        planted = text.replace("`dev_gate_set`, one gate set", "`dev_release`, one gate set").replace(
            "::a_red_ci_run_refuses_the_merge_gate`", "::a_test_nobody_wrote`")
        self.assertEqual(
            dangling(planted),
            ["dev_release", "crates/actions/tests/development_project.rs::a_test_nobody_wrote"],
        )

    def test_the_scenarios_bound_here_name_a_test_that_runs(self) -> None:
        self.assertEqual(unbound(BOUND), [])
        self.assertEqual(unbound({"X": BOUND["T6-WP0.5"] + "_gone", **BOUND}), ["X"])

    # @verify=T6-WP0.3
    def test_the_record_check_refuses_an_unapproved_contract_and_a_stale_baseline(self) -> None:
        node = {"id": "n1", "kind": "work_package", "title": "WP one"}
        contract = {"id": "c1", "title": "Architecture contract — T6", "status": "live",
                    "requested_by": "a", "approved_by": "b"}
        baseline = {"id": "b1", "kind": "scope", "approved_by": "b", "taken_at": "1", "snapshot": {"wbs": [node]}}

        def check(contracts: list[dict], baseline: dict) -> tuple[int, list[str]]:
            """The command itself, as a reader runs it: its exit code and what it prints."""
            with tempfile.TemporaryDirectory() as directory:
                readback = Path(directory) / "readback.json"
                readback.write_text(json.dumps({
                    "contracts": {"items": contracts}, "baselines": {"items": [baseline]},
                    "wbs": {"items": [node]},
                }), encoding="utf-8")
                done = subprocess.run(
                    [sys.executable, "-I", __file__, "--record", str(readback)],
                    capture_output=True, text=True, check=False,
                )
            self.assertEqual(done.stderr, "")
            return done.returncode, done.stdout.splitlines()

        self.assertEqual(check([contract], baseline), (0, ["the live contract and scope baseline hold"]))
        none = (1, ["MISSING: no re-baselined architecture contract"])
        self.assertEqual(check([], baseline), none)
        self.assertEqual(check([{**contract, "superseded_by_id": "c2"}], baseline), none)
        self.assertEqual(check([{**contract, "status": "draft", "approved_by": None}], baseline),
                         (1, ["MISSING: contract c1 is draft with no approval"]))
        self.assertEqual(check([{**contract, "approved_by": "a"}], baseline),
                         (1, ["MISSING: contract c1 was approved by its requester"]))
        stale = (1, ["MISSING: the approved scope baseline does not hold `WP one`"])
        self.assertEqual(check([contract], {**baseline, "snapshot": {"wbs": []}}), stale)
        self.assertEqual(check([contract], {**baseline, "approved_by": None}), stale)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--record":
        found = record_gaps(json.loads(Path(sys.argv[2]).read_text(encoding="utf-8")))
        print("\n".join(f"MISSING: {gap}" for gap in found) or "the live contract and scope baseline hold")
        sys.exit(1 if found else 0)
    unittest.main(verbosity=2)
