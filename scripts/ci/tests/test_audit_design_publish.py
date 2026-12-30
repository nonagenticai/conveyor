#!/usr/bin/env python3
"""#2856 — DESIGN-PUBLISH acceptance: P1 executable manifest, P2 provenance open, P3 live row open.

@verify=DESIGN-PUBLISH.1 — the declared gate is discharged by an executable capability check
@verify=DESIGN-PUBLISH.2 — every closure output names its real gate and commit (OPEN: recorded, not claimed)
@verify=DESIGN-PUBLISH.3 — the live status is corrected to the measured state (OPEN: held open, gaps recorded)

The tags are the PR contract's bindings. Each test runs its scenario positively on the
repository state and negatively on a fixture that must be refused.
"""

from __future__ import annotations

import copy
import html
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def ensure_design_pack() -> None:
    """Materialise the published design-pack bundle in a clean checkout.

    The scenario-attest job checks out only the head commit; docs/design/data and
    docs/design/docs are build outputs and absent there. Install the published
    pinned design-pack bundle (docs/evidence/design-pack-snapshot-pin.json) and
    repin the manifest to the branch's own tracked inputs (actions.json,
    issues.json) — the installer keeps those two files as the branch's own and
    carries the bundle's manifest entries, and build-design-pack.sh repins them
    before check-data.cjs reads the index — so the assertions read the real index
    and pages instead of failing on a missing or half-materialised build artefact.
    """
    pack = ROOT / "docs" / "design"
    if (pack / "docs" / "outputs.js").is_file() and (pack / "data" / "manifest.json").is_file():
        return
    installer = ROOT / "scripts" / "ci" / "install-design-pack-pin.sh"
    completed = subprocess.run(
        ["bash", str(installer)],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise AssertionError(
            "materialise the design pack failed (exit %s): %s"
            % (completed.returncode, (completed.stderr or completed.stdout)[-800:])
        )
    repin = subprocess.run(
        [
            sys.executable,
            "-I",
            str(ROOT / "docs" / "design" / "scripts" / "repin-manifest.py"),
            "--data-dir",
            str(pack / "data"),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if repin.returncode != 0:
        raise AssertionError(
            "repin the design-pack manifest failed (exit %s): %s"
            % (repin.returncode, (repin.stderr or repin.stdout)[-800:])
        )


def setUpModule() -> None:
    ensure_design_pack()
KEY = "DESIGN-PUBLISH"
ISSUE = 2856
PROJECT_ID = "01a1d039-0d39-7414-b43c-450de170ffe1"
CHECK_ID = "DESIGN-PUBLISH-capability-gate"
SCRIPT = ROOT / "scripts" / "check-design-publish-gate.py"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
EVIDENCE_DIR = ROOT / "docs" / "evidence" / "rework" / KEY
GAP = EVIDENCE_DIR / "p2-provenance-gap.json"
PROVENANCE = EVIDENCE_DIR / "output-provenance.json"
LIVE = EVIDENCE_DIR / "2026-12-16-projects-get.json"
REOPEN = EVIDENCE_DIR / "projects-reopen.json"
REVIEW_REPAIR = EVIDENCE_DIR / "review-repair.md"
STATUS_REOPEN = EVIDENCE_DIR / "status-reopen.md"
GAPS_MD = EVIDENCE_DIR / "status-gaps.md"
PACK_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
REPIN = ROOT / "docs" / "design" / "scripts" / "repin-manifest.py"
PACK = ROOT / "docs" / "design"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
# The two DESIGN-PUBLISH work packages the project board carries (ADR 0043): each names its
# requirement, its declared output and the scenarios this module tags. The delivery of the
# project is the delivery of these two work packages.
DESIGN_PUBLISH_WORK_PACKAGES = {
    "dbe8b400-3893-5e04-a21b-a28ad65028ce": {
        "output": "DESIGN-PUBLISH:architecture-design",
        "output_kind": "architecture-design",
        "requirement": "RQ-02",
        "anchor": 3899,
    },
    "337326c8-b0c4-58ca-a4e7-acfe3d6cbb92": {
        "output": "DESIGN-PUBLISH:project-brief",
        "output_kind": "project-brief",
        "requirement": "RQ-02",
        "anchor": 3900,
    },
}
DESIGN_PUBLISH_SCENARIOS = ("DESIGN-PUBLISH.1", "DESIGN-PUBLISH.2", "DESIGN-PUBLISH.3")
# Every scenario id acceptance/programme/DESIGN-PUBLISH.toml declares, those of other harnesses included.
# Pinned, so that an id cannot disappear from the manifest and the plan together.
DESIGN_PUBLISH_DECLARED_SCENARIOS = (
    "DESIGN-PUBLISH.1",
    "DESIGN-PUBLISH.2",
    "DESIGN-PUBLISH.3",
    "DESIGN-PUBLISH.4",
)


def design_publish_work_packages() -> dict:
    """The DESIGN-PUBLISH work_package nodes of the A3 plan, keyed by id."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    return {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == PROJECT_ID
    }


PLACEHOLDER = re.compile(
    r"\b(TODO|TBD|FIXME|lorem ipsum|gate unrecorded|placeholder output)\b", re.IGNORECASE
)


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    # Register before exec: dataclasses resolves the module via sys.modules while the class
    # body runs (Python <= 3.14 raises AttributeError on a module absent from sys.modules).
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def parse_outputs_index(text: str) -> dict | None:
    start = text.rfind("window.CONVEYOR_OUTPUTS")
    if start < 0:
        return None
    body = text[text.index("=", start) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    return json.loads(body.strip())


def visible_text(page: str) -> str:
    stripped = re.sub(
        r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>",
        " ",
        page,
        flags=re.S | re.I,
    )
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", stripped))).strip()


def load_toml(path: Path) -> dict:
    import tomllib

    return tomllib.loads(path.read_text(encoding="utf-8"))


def load_verifier():
    """The repository's own verifier, so the negative fixture is its real gate rule."""
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "verify_project", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_checker():
    import importlib.util

    spec = importlib.util.spec_from_file_location("check_design_publish_gate", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool = True) -> bool:
    """Closed only when P1 and P2 pass; otherwise the row stays held open with gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status in ("active", "draft", "paused"):
        return bool(gaps_recorded)
    return False


def output_problems(outputs: list[dict], pages: dict[str, str]) -> list[str]:
    """P2's pure rule: gate, commit, real owner and no placeholder content."""
    problems: list[str] = []
    for entry in outputs:
        provenance = entry.get("provenance") or {}
        ident = str(entry.get("id"))
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            problems.append(f"{ident}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            problems.append(f"{ident}: no recorded commit")
        owner = provenance.get("owner")
        if not owner or owner in ("FR Test", "conveyor-e2e"):
            problems.append(f"{ident}: owner {owner!r} is not a real author")
        page = pages.get(ident, "")
        if PLACEHOLDER.search(page):
            problems.append(f"{ident}: placeholder or unrecorded gate content")
    return problems


class CapabilityManifestTests(unittest.TestCase):
    def test_manifest_discharges_the_gate(self):
        """@verify=DESIGN-PUBLISH.1 — the manifest carries an executable check that exits 0."""
        manifest = load_toml(MANIFEST)
        project = manifest.get("project", {})
        self.assertEqual(project.get("key"), KEY)
        self.assertTrue(str(project.get("gate") or "").strip())
        self.assertIn(CHECK_ID, project.get("gate_checks") or [])
        rows = [r for r in manifest["check"] if r.get("id") == CHECK_ID]
        self.assertEqual(len(rows), 1)
        check = rows[0]
        self.assertEqual(check.get("kind"), "command")
        self.assertIn("scripts/check-design-publish-gate.py", check.get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("self-test OK", completed.stdout)

        module = load_checker()
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        if (ROOT / "docs" / "design" / "data" / "programme.json").is_file():
            live = subprocess.run(
                [sys.executable, "-I", str(SCRIPT)],
                cwd=str(ROOT),
                capture_output=True,
                text=True,
            )
            self.assertEqual(live.returncode, 0, live.stdout + live.stderr)
            self.assertIn("PASS project=DESIGN-PUBLISH", live.stdout)

        verifier = load_verifier()
        required, detail = verifier.gate_problem(
            {"project": {"key": KEY, "gate": "x", "gate_checks": []}}, {"status": "active"}, []
        )
        self.assertTrue(required)
        self.assertIn("no executable checks", detail)
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, [])
        self.assertTrue(required)
        self.assertIn("did not run", detail)
        all_pass = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        self.assertEqual(
            verifier.gate_problem(manifest, {"status": "active"}, all_pass), (True, None)
        )
        capability_fail = [
            {
                "id": identifier,
                "result": "fail" if identifier == CHECK_ID else "pass",
            }
            for identifier in project["gate_checks"]
        ]
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, capability_fail)
        self.assertTrue(required)
        self.assertIn(CHECK_ID, detail)

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), KEY)
        self.assertEqual(receipt.get("manifest"), f"acceptance/programme/{KEY}.toml")
        self.assertRegex(str(receipt.get("snapshot", {}).get("git_sha")), r"^[0-9a-f]{40}$")
        by_id = {r["id"]: r for r in receipt.get("checks", [])}
        self.assertEqual(by_id[CHECK_ID]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-contract"]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-review"]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-capability-gate"]["exit"], 0)

        # The two DESIGN-PUBLISH work packages are declared by the A3 plan with their requirement, their
        # declared output and the behavioural scenarios acceptance/programme/DESIGN-PUBLISH.toml declares.
        # The manifest is the source of the ids: a plan row or a work package that drops,
        # invents or reorders a scenario is refused (project board identity, ADR 0043).
        nodes = design_publish_work_packages()
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        project = next(p for p in plan["projects"] if p["key"] == "DESIGN-PUBLISH")
        declared = [
            str(row["id"])
            for row in load_toml(MANIFEST).get("scenario") or []
        ]
        self.assertEqual(tuple(declared), DESIGN_PUBLISH_DECLARED_SCENARIOS)
        self.assertEqual(project.get("scenario_status"), "behavioural")
        self.assertEqual(project.get("scenario_ids"), declared)
        self.assertEqual(set(nodes), set(DESIGN_PUBLISH_WORK_PACKAGES))
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            node = nodes[wp_id]
            self.assertEqual(node.get("outputs"), [expected["output"]], wp_id)
            self.assertEqual(node.get("requirements"), [expected["requirement"]], wp_id)
            self.assertEqual(node.get("scenarios"), declared, wp_id)


class PlanAcceptanceTests(unittest.TestCase):
    def test_plan_claims_no_acceptance_the_snapshot_does_not_support(self):
        """An accepted DESIGN-PUBLISH plan node needs an accepted row in the design-pack snapshot."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")
        self.assertEqual(rule.acceptance_problems(plan, ROOT, {"DESIGN-PUBLISH"}), [])


class PackMaterialisationTests(unittest.TestCase):
    def test_manifest_repin_rule_refuses_a_stale_manifest_and_accepts_the_repinned_one(self):
        """@verify=DPPACK.1 — the materialised manifest attests the tree; a stale entry is refused."""
        # Positive: the materialised pack's manifest attests every data file on disk. The pinned
        # installer keeps the branch's own tracked actions.json and issues.json and carries the
        # bundle's manifest entries, so a clean-checkout materialisation that stops after the
        # install fails here and in the capability gate's check-data.cjs.
        self.assertTrue(
            (PACK / "data" / "manifest.json").is_file(), "the design pack is not materialised"
        )
        current = subprocess.run(
            [sys.executable, "-I", str(REPIN), "--data-dir", str(PACK / "data"), "--check"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(current.returncode, 0, current.stdout + current.stderr)

        # Negative fixture: a manifest entry whose sha256 disagrees with the file on disk is
        # refused by --check naming the changed file, passes after the repin rewrites it, and is
        # refused again when the file changes after the repin. The copied script resolves its
        # repository root from its own path, so the fixture stays inside the temp tree.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            scripts = root / "docs" / "design" / "scripts"
            data = root / "docs" / "design" / "data"
            scripts.mkdir(parents=True)
            data.mkdir(parents=True)
            repin = scripts / "repin-manifest.py"
            repin.write_text(REPIN.read_text(encoding="utf-8"), encoding="utf-8")
            sample = data / "sample.json"
            sample.write_text('{"a": 1}\n', encoding="utf-8")
            manifest = {
                "schema": "design-snapshot/v1",
                "files": [
                    {
                        "path": "sample.json",
                        "sha256": "0" * 64,
                        "bytes": len(sample.read_bytes()),
                        "records": 0,
                    }
                ],
            }
            (data / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")

            def run_repin(*args):
                return subprocess.run(
                    [sys.executable, "-I", str(repin), "--data-dir", str(data), *args],
                    cwd=str(root),
                    capture_output=True,
                    text=True,
                )

            stale = run_repin("--check")
            self.assertEqual(stale.returncode, 1, stale.stdout + stale.stderr)
            self.assertIn("sample.json", stale.stdout + stale.stderr)

            rewritten = run_repin()
            self.assertEqual(rewritten.returncode, 0, rewritten.stdout + rewritten.stderr)
            self.assertIn("1 changed", rewritten.stdout)
            fixed = run_repin("--check")
            self.assertEqual(fixed.returncode, 0, fixed.stdout + fixed.stderr)

            sample.write_text('{"a": 2}\n', encoding="utf-8")
            drifted = run_repin("--check")
            self.assertEqual(drifted.returncode, 1, drifted.stdout + drifted.stderr)
            self.assertIn("sample.json", drifted.stdout + drifted.stderr)


class ProvenanceGapTests(unittest.TestCase):
    def test_p2_provenance_gap_is_recorded_open(self):
        """@verify=DESIGN-PUBLISH.2 — P2 is recorded OPEN, owned by #2918, not falsely closed."""
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        self.assertEqual(gap["project"], KEY)
        self.assertEqual(gap["state"], "OPEN")
        self.assertGreater(gap["outputs"], 0)
        self.assertEqual(gap["commit_recorded"], gap["outputs"])
        self.assertEqual(gap["gate_recorded"], gap["outputs"])
        self.assertEqual(gap["retrospective_titled"], 31)
        self.assertEqual(gap["attachment_only_rendered_svg"], 4)
        self.assertEqual(gap["placeholder_marker_pages"], 0)
        self.assertEqual(gap["renders_unrecorded_commit_pages"], 0)
        self.assertIn("#2918", gap["owner"])

        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence["outputs_total"], gap["outputs"])
        self.assertEqual(evidence["commit_recorded"], gap["commit_recorded"])
        self.assertEqual(evidence["gate_recorded"], gap["gate_recorded"])
        self.assertTrue(evidence["assertions"]["every_output_has_gate"])
        self.assertTrue(evidence["assertions"]["every_output_has_commit"])
        self.assertTrue(evidence["assertions"]["every_output_has_real_owner"])
        self.assertTrue(evidence["assertions"]["every_output_page_exists"])
        self.assertTrue(evidence["assertions"]["no_placeholder_or_todo_marker"])
        self.assertEqual(len(evidence["outputs"]), gap["outputs"])
        self.assertEqual(evidence["assertions"]["problems"], [])

        manifest = load_toml(MANIFEST)
        self.assertNotIn("allow", manifest, "an [[allow]] block is refused")
        for row in manifest.get("check", []):
            text = (str(row.get("id")) + " " + str(row.get("description"))).lower()
            self.assertNotIn("provenance", text, "the manifest must not claim P2 discharged")
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P2", gaps_text)
        self.assertIn("OPEN", gaps_text)
        self.assertIn("#2918", gaps_text)
        self.assertIn("not closed by this lane", gaps_text)

        # P2's owner/placeholder rule: positive accepted, negative fixtures refused.
        fixtures = [
            {
                "id": "o1",
                "provenance": {"gate": "g-1", "commit": "a" * 40, "owner": "georgiedekker"},
            }
        ]
        self.assertEqual(output_problems(fixtures, {"o1": "<main>real body</main>"}), [])
        for mutate in (
            lambda rows: rows[0]["provenance"].update(gate=""),
            lambda rows: rows[0]["provenance"].update(commit=""),
            lambda rows: rows[0]["provenance"].update(owner="FR Test"),
        ):
            bad = json.loads(json.dumps(fixtures))
            mutate(bad)
            self.assertTrue(output_problems(bad, {"o1": "<main>real body</main>"}))
        self.assertTrue(
            output_problems(fixtures, {"o1": "<main>TODO placeholder output</main>"})
        )

        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        if PACK_INDEX.is_file():
            real = subprocess.run(
                ["node", str(CHECK_OUTPUTS)],
                cwd=str(ROOT),
                capture_output=True,
                text=True,
            )
            self.assertEqual(real.returncode, 0, real.stdout + real.stderr)
            text = PACK_INDEX.read_text(encoding="utf-8")
            index = json.loads(text[text.find("{") : text.rfind("}") + 1])
            mine = [o for o in index.get("outputs", []) if o.get("project_id") == PROJECT_ID]
            self.assertEqual(len(mine), gap["outputs"])
            self.assertEqual(sorted(o["id"] for o in mine), sorted(r["id"] for r in evidence["outputs"]))

        # Every DESIGN-PUBLISH work package's declared output is published in the materialised
        # pack with a substantive page and passes this module's own output-provenance rule: the
        # deliverable exists and the rule holds.
        self.assertTrue(PACK_INDEX.is_file(), "the design pack is not materialised")
        index = parse_outputs_index(PACK_INDEX.read_text(encoding="utf-8"))
        published: dict[str, list[dict]] = {}
        for entry in index.get("outputs") or []:
            if entry.get("project_id") != PROJECT_ID:
                continue
            kind = (entry.get("provenance") or {}).get("kind")
            published.setdefault(str(kind), []).append(entry)
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            entries = published.get(expected["output_kind"]) or []
            self.assertTrue(entries, f"{wp_id}: no published {expected['output']}")
            good = []
            for entry in entries:
                page_path = PACK / entry["path"]
                self.assertTrue(page_path.is_file(), entry["id"])
                page = page_path.read_text(encoding="utf-8", errors="replace")
                if output_problems([entry], {entry["id"]: page}) == [] and len(
                    visible_text(page).split()
                ) >= 120:
                    good.append(entry["id"])
            self.assertTrue(
                good,
                f"{wp_id}: no published {expected['output']} carries gate, commit, owner "
                "and a substantive page",
            )


class StatusTruthTests(unittest.TestCase):
    def test_live_status_held_open_with_gaps_recorded(self):
        """@verify=DESIGN-PUBLISH.3 — the live row is not closed while P2 is open; gaps are recorded."""
        self.assertFalse(status_rule("closed", True, False))
        self.assertFalse(status_rule("closed", False, True))
        self.assertTrue(status_rule("closed", True, True))
        self.assertTrue(status_rule("active", True, False))
        self.assertFalse(status_rule("active", False, False, gaps_recorded=False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {c["id"]: c for c in receipt.get("checks", [])}
        p1_pass = receipt.get("verdict") == "green"
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        p2_pass = gap.get("state") == "CLOSED"
        self.assertEqual(by_id[CHECK_ID]["result"], "pass", "the capability check did not pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-review"]["result"], "pass")
        self.assertFalse(p1_pass, "the receipt must not claim a false green")
        self.assertFalse(p2_pass, "P2 must be open in this lane")
        self.assertEqual(
            receipt.get("verdict"), "red", "the receipt is red on the real open packages"
        )
        failures = " ".join(receipt.get("failures") or [])
        self.assertIn("DESIGN-PUBLISH-wsjf", failures)
        self.assertIn(
            "every value input is zero",
            failures,
            "the WSJF zeros are named in the receipt",
        )
        self.assertIn("DESIGN-PUBLISH-artefact-standard", failures)
        self.assertIn("DESIGN-PUBLISH-rework", failures)
        self.assertIn("project_in_unauthorised_tranche:DESIGN-PUBLISH", failures)

        readback = json.loads(LIVE.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), PROJECT_ID)
        self.assertEqual(row.get("key"), KEY)
        status = str(row.get("status"))
        self.assertNotEqual(status, "closed", "the live row is closed while P2 is open")
        self.assertEqual(status, "active")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(gaps_recorded)
        self.assertTrue(meta.get("reopen_cost"))
        self.assertEqual(meta.get("reopen_decision_ref"), "01a2757d-b30b-7256-990c-b6bed029befa")
        self.assertTrue(meta.get("reopened_at"))
        self.assertIn("P2", meta["reopen_reason"])
        self.assertIn("#2918", meta["reopen_reason"])
        self.assertTrue(status_rule(status, p1_pass, p2_pass, gaps_recorded))

        reopen_text = REOPEN.read_text(encoding="utf-8")
        self.assertIn("projects.reopen", reopen_text)
        self.assertIn("active", reopen_text)
        repair = REVIEW_REPAIR.read_text(encoding="utf-8")
        self.assertIn("409", repair)
        self.assertIn("01a28000-7164-7445-8fb6-4b981f2125eb", repair)
        self.assertIn("01a2757d-b30b-7256-990c-b6bed029befa", repair)
        status_text = STATUS_REOPEN.read_text(encoding="utf-8")
        self.assertIn("projects.reopen", status_text)
        self.assertIn("active", status_text)
        self.assertIn("#2918", status_text)
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P3", gaps_text)
        self.assertIn("RECONCILED", gaps_text)

        # ADR 0043 acceptance: a work_package_acceptance/v1 record for each DESIGN-PUBLISH work
        # package is admitted only with a merged PR that names it, that PR's merge SHA and a
        # passing receipt for every DESIGN-PUBLISH scenario at that SHA; a failed or stale
        # receipt is refused.
        lineage = load_by_path(
            "work_package_lineage", ROOT / "scripts" / "ci" / "work_package_lineage.py"
        )
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        open_record = copy.deepcopy(plan)
        for node in open_record.get("wbs_nodes") or []:
            if isinstance(node, dict) and node.get("kind") == "work_package":
                node["status"] = "open"
        merge_sha = "a" * 40
        scenarios = "\n".join(
            f"  @verify={sid}\n  Scenario: s{sid}\n    Given a\n    When b\n    Then c"
            for sid in DESIGN_PUBLISH_SCENARIOS
        )
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            anchor = expected["anchor"]
            pr_body = (
                f"Closes #{anchor}\n\n## Acceptance criteria\n\n```gherkin\nFeature: f\n"
                + scenarios
                + "\n```\n"
            )
            pr = {
                "number": anchor,
                "state": "MERGED",
                "merged_at": "2026-12-28T00:00:00Z",
                "merge_commit_sha": merge_sha,
                "labels": [f"wp:{wp_id}"],
                "head_ref": f"wp/DESIGN-PUBLISH-{wp_id[:8]}-delivery",
                "body": pr_body,
            }
            acceptance = {
                "work_package_id": wp_id,
                "status": "accepted",
                "evidence": {
                    "pr_number": anchor,
                    "merge_sha": merge_sha,
                    "scenarios": {
                        sid: {"result": "pass", "sha": merge_sha}
                        for sid in DESIGN_PUBLISH_SCENARIOS
                    },
                },
            }
            verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
            self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
            failed = copy.deepcopy(acceptance)
            failed["evidence"]["scenarios"]["DESIGN-PUBLISH.2"]["result"] = "fail"
            self.assertFalse(
                lineage.acceptance_verdict(open_record, failed, [pr], None)["ready"], wp_id
            )
            stale = copy.deepcopy(acceptance)
            stale["evidence"]["scenarios"]["DESIGN-PUBLISH.3"]["sha"] = "b" * 40
            self.assertFalse(
                lineage.acceptance_verdict(open_record, stale, [pr], None)["ready"], wp_id
            )
            unmerged = dict(pr, state="OPEN", merged_at=None)
            self.assertFalse(
                lineage.acceptance_verdict(open_record, acceptance, [unmerged], None)["ready"],
                wp_id,
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
