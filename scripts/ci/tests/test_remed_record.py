#!/usr/bin/env python3
"""Acceptance tests of project REMED: the recorder, the seed checks, receipts and the G3 gate.

Each test runs the shipped function or command on a temporary record. Offline: no network, no
database, no live record. One test proves one work package. Its helpers are `nine_gate_fixture.py`
(a project that passes all nine gates) and `test_programme_rebaseline_record.py` (the recorder's
stub of the live record).
"""

from __future__ import annotations

import copy
import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
import uuid
from collections.abc import Callable
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
sys.path.insert(0, str(ROOT / "scripts" / "ci" / "tests"))
import nine_gate_fixture as fixture  # noqa: E402
import test_programme_rebaseline_record as recorder  # noqa: E402

import nine_gate_evaluator as evaluator  # noqa: E402

Row = dict[str, Any]


def load(name: str, path: Path) -> Any:
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def uid(label: str) -> str:
    return str(uuid.uuid5(uuid.NAMESPACE_URL, label))


class Scratch(unittest.TestCase):
    maxDiff = None

    def setUp(self) -> None:
        scratch = tempfile.TemporaryDirectory(prefix="remed-record-")
        self.addCleanup(scratch.cleanup)
        self.tmp = Path(scratch.name)

    def python(self, script: Path, *args: str) -> tuple[int, str]:
        done = subprocess.run(
            [sys.executable, "-I", str(script), *args], capture_output=True, text=True, check=False
        )
        return done.returncode, done.stdout + done.stderr


class RemedRecord(Scratch):
    def test_the_recorder_writes_only_on_the_owners_published_acceptance(self) -> None:
        """@verify=REMED-DECISIONS.1"""
        sandbox, plan, meta = recorder.build_mini_fixture(self.tmp)
        state = recorder.stub_state(meta)
        decision = state["decision_id"]

        def act(mode: str, **document: Any) -> tuple[int, str, list[str]]:
            """Exit code, output and the write actions called, with the document changed."""
            changed = copy.deepcopy(state)
            if document.get("missing"):
                changed["documents"] = {}
            else:
                changed["documents"][decision].update(document)
            code, out, err, calls = recorder.run_recorder(
                ["--plan", str(plan), "--root", str(sandbox), "--programme-id", state["programme_id"],
                 mode, "--decision-ref", decision, "--evidence", str(plan)],
                changed, self.tmp,
            )
            return code, out + err, [c["action"] for c in calls if c["action"] in recorder.WRITE_ACTIONS]

        for mode, document in (
            ("--apply", {"missing": True}),
            ("--request-gates", {"status": "draft", "published_at": None}),
            ("--apply", {"title": "Rename the logo", "body": "Approved.", "meta": {}}),
        ):
            with self.subTest(mode, document=document):
                code, said, writes = act(mode, **document)
                self.assertNotEqual(code, 0, said)
                self.assertIn("owner-acceptance", said)
                self.assertEqual(writes, [])
        code, said, writes = act("--request-gates")
        self.assertEqual(code, 0, said)
        self.assertEqual(set(writes), {"approvals.request"}, "gates are opened and none is decided")

    def test_a_seed_that_departs_from_the_plan_is_refused(self) -> None:
        """@verify=REMED-SEED.1"""
        # The repository with its own seed directory: everything else is a link to the real file.
        for entry in ROOT.iterdir():
            if entry.name != "seed":
                (self.tmp / entry.name).symlink_to(entry)
        (self.tmp / "seed").mkdir()
        for entry in (ROOT / "seed").iterdir():
            (self.tmp / "seed" / entry.name).symlink_to(entry)
        target = self.tmp / "seed" / "programme.json"
        committed = json.loads(target.read_text(encoding="utf-8"))
        target.unlink()

        def check(script: str, change: Callable[[dict[str, Row]], Any] | None = None) -> tuple[int, str]:
            seed = copy.deepcopy(committed)
            if change:
                projects = {project["key"]: project for project in seed["projects"]}
                change(projects)
                seed["projects"] = list(projects.values())
            target.write_text(json.dumps(seed), encoding="utf-8")
            return self.python(ROOT / "scripts" / script, "--root", str(self.tmp))

        plan_check, trace_check = "check-remediation-plan.py", "check-architecture-trace.py"
        for script in (plan_check, trace_check):
            code, said = check(script)
            self.assertEqual(code, 0, said)

        code, said = check(trace_check, lambda projects: projects["T1"]["meta"].update(tranche=99))
        self.assertEqual(code, 1, said)
        self.assertIn("T1: seed tranche 99 differs from the A3 plan tranche", said)
        code, said = check(trace_check, lambda projects: projects.pop("T1"))
        self.assertEqual(code, 1, said)
        self.assertIn("A3 plan projects absent from seed: ['T1']", said)

        key, needs = next(
            (project["key"], project["meta"]["depends_on"][0]["to"])
            for project in committed["projects"]
            if project["meta"].get("depends_on")
        )
        code, said = check(plan_check, lambda projects: projects[key]["meta"]["depends_on"].pop(0))
        self.assertEqual(code, 1, said)
        self.assertIn("plan dependency pairs differ from the seed", said)
        self.assertIn(f"('{key}', '{needs}')", said)


class RemedReceipts(Scratch):
    """The checks that read a project's record of executed scenarios, and the command that writes it."""

    def setUp(self) -> None:
        super().setUp()
        self.verifier = load("verify_project", ROOT / "scripts" / "verify-project.py")
        project = fixture.build(self.tmp, "green")
        self.snapshot = self.verifier.Snapshot(project["data"])
        self.receipt = project["evidence"] / fixture.KEY / "scenario-runs.json"
        self.manifest = project["manifest_dir"] / f"{fixture.KEY}.toml"
        self.recorded = json.loads(self.receipt.read_text(encoding="utf-8"))

    def check(self, name: str, receipt: Row | None = None) -> tuple[bool, str]:
        fixture.write_json(self.receipt, receipt or self.recorded)
        self.snapshot.acceptance_manifest = self.verifier.load_manifest(self.manifest)
        self.snapshot.acceptance_manifest_path = self.manifest
        return self.verifier.CHECKS[name](self.snapshot, fixture.KEY, {})

    def test_a_receipt_that_is_not_of_this_tree_is_refused(self) -> None:
        """@verify=REMED-WAVE2.1"""
        # The design pages carry an evidence folder too; the receipt is read from the repository's.
        (self.tmp / "docs" / "design" / "docs" / "evidence" / "rework").mkdir(parents=True)
        passed, said = self.check("scenario_runs")
        self.assertTrue(passed, said)
        for field, reason in (
            ("source_sha", "records no source_sha"),
            ("scenario_files", "records no scenario_files"),
        ):
            with self.subTest(field):
                passed, said = self.check(
                    "scenario_runs", {k: v for k, v in self.recorded.items() if k != field}
                )
                self.assertFalse(passed)
                self.assertIn(reason, said)
        (self.tmp / fixture.SCENARIO_FILE).write_text("echo changed\n", encoding="utf-8")
        passed, said = self.check("scenario_runs")
        self.assertFalse(passed)
        self.assertIn(
            f"a scenario file has changed since the receipt was recorded: {fixture.SCENARIO_FILE}", said
        )

    def test_scope_is_covered_only_by_scenarios_that_passed(self) -> None:
        """@verify=T0C.2"""
        passed, said = self.check("scope_coverage")
        self.assertTrue(passed, said)

        failed = copy.deepcopy(self.recorded)
        failed["runs"][0]["scenario_keys"] = ["FIX.1"]
        failed["runs"].append({**failed["runs"][0], "scenario_keys": ["FIX.2"], "status": "failed", "exit": 1})
        passed, said = self.check("scope_coverage", failed)
        self.assertFalse(passed)
        self.assertIn("scenario run failed or did not pass for @verify id(s): FIX.2", said)

        without = copy.deepcopy(self.recorded)
        without["runs"][0]["scenario_keys"] = ["FIX.1"]
        passed, said = self.check("scope_coverage", without)
        self.assertFalse(passed)
        self.assertIn("no passing scenario_keys run for @verify id(s): FIX.2", said)

        committed = self.manifest.read_text(encoding="utf-8")

        def refusal(old: str, new: str) -> str:
            """What the check says after one change of the manifest, with a receipt that fits it."""
            self.assertEqual(committed.count(old), 1)
            text = committed.replace(old, new)
            self.manifest.write_text(text, encoding="utf-8")
            receipt = copy.deepcopy(self.recorded)
            receipt["scenario_files"][f"acceptance/programme/{fixture.KEY}.toml"] = fixture.digest(text)
            passed, said = self.check("scope_coverage", receipt)
            self.assertFalse(passed)
            self.assertNotIn("has changed since", said)
            return said

        output = '[[scope]]\nkind = "output"\nid = "O1"\nscenarios = ["FIX.2"]\n'
        self.assertRegex(refusal(output, ""), r"baseline [^;]*O1[^;]* maps to no @verify scenario")
        self.assertIn(
            "scope output O1 names @verify scenario(s) no [[scenario]] declares: FIX.9",
            refusal(output, output.replace("FIX.2", "FIX.9")),
        )

    def test_the_run_record_says_what_each_scenario_really_did(self) -> None:
        """@verify=T0C.1"""
        root = self.tmp / "repo"
        for folder in ("scripts/ci/tests", "acceptance/programme"):
            (root / folder).mkdir(parents=True)
        (root / "scripts" / "verify-project.py").symlink_to(ROOT / "scripts" / "verify-project.py")
        scripts = {
            "passes": "echo 'ok: RUN.1'\n",
            "fails": "echo 'ok: RUN.2'\nexit 3\n",
            "silent": "echo done\n",
        }
        for name, text in scripts.items():
            (root / "scripts" / "ci" / "tests" / f"{name}.sh").write_text(text, encoding="utf-8")
        manifest = root / "acceptance" / "programme" / "RUN.toml"
        receipt = root / "docs" / "evidence" / "rework" / "RUN" / "scenario-runs.json"

        def produce(*commands: str) -> tuple[int, str]:
            receipt.unlink(missing_ok=True)
            manifest.write_text("".join(
                f'[[scenario]]\nid = "RUN.{number}"\ncommand = "{command}"\n'
                for number, command in enumerate(commands, start=1)
            ), encoding="utf-8")
            return self.python(
                ROOT / "scripts" / "ci" / "scenario_runs.py", "--project", "RUN", "--root", str(root),
                "--snapshot-sha", "a" * 40, "--source-sha", "c" * 40,
            )

        harness = "bash scripts/ci/tests/{}.sh RUN.{}".format
        code, said = produce(harness("passes", 1), harness("fails", 2), harness("silent", 3))
        self.assertEqual(code, 1, said)
        written = json.loads(receipt.read_text(encoding="utf-8"))
        self.assertEqual(
            [(run["scenario_keys"], run["status"], run["exit"]) for run in written["runs"]],
            [(["RUN.1"], "passed", 0), (["RUN.2"], "failed", 3), (["RUN.3"], "failed", 0)],
        )
        self.assertNotIn("FAILED RUN.1", said)
        self.assertIn("FAILED RUN.2 (exit 3)", said)
        self.assertIn("FAILED RUN.3 (exit 0)", said)
        self.assertEqual((written["snapshot"]["git_sha"], written["source_sha"]), ("a" * 40, "c" * 40))
        files = {f"scripts/ci/tests/{name}.sh": fixture.digest(text) for name, text in scripts.items()}
        files["acceptance/programme/RUN.toml"] = fixture.digest(manifest.read_text(encoding="utf-8"))
        self.assertEqual(written["scenario_files"], files)

        code, said = produce(harness("passes", 1))
        self.assertEqual(code, 0, said)
        for command in ("", "true", harness("absent", 1)):
            with self.subTest(command):
                code, said = produce(command)
                self.assertEqual(code, 2, said)
                self.assertIn("refused: scenario RUN.1", said)
                self.assertFalse(receipt.exists(), "a refusal writes no record")


PACKAGE = {
    "id": "wp", "project_id": "project-1", "kind": "work_package", "title": "Package",
    "status": "accepted", "card_id": "card-1", "evidence": ["docs/SPEC.md"],
}
#: Steps that are no registered executor's succeeded run of the scenario.
NOT_EXECUTED = {
    "a command its caller chose": {"action": "verify.command"},
    **{name: {"action": name} for name in ("gate", "start", "end", "wait", "condition")},
    "no action": {"action": None},
    "agent": {"action": "agent.run"},
    "unregistered": {"action": "cards.get"},
    "failed": {"status": "failed"},
    "other scenario": {"scenario_keys": ["other"]},
}


class RemedNineGates(Scratch):
    """G3: an accepted package needs a recorded run that executed its scenario."""

    @staticmethod
    def work(
        cited: Any, step: Row | None = None, run: Row | None = None, steps: bool = True, verified: Any = True
    ) -> Row:
        evidence = [{"scenario": "scenario", **cited}] if isinstance(cited, dict) else cited
        return {
            "cards": [{"id": "card-1", "spec": {
                "version": 1, "scenarios": [{"key": "scenario", "verify": "FIX.1"}],
                "dod": [{"scenario": "scenario", "verified": verified, "evidence": evidence}],
            }}],
            "runs": [{
                "id": uid("run"), "card_id": "card-1", "status": "succeeded",
                "scenario_keys": ["scenario"], "work_package_spec_version": 1, **(run or {}),
            }],
            "run_steps": [{
                "id": uid("step"), "run_id": uid("run"), "status": "succeeded",
                "action": "ci.scenario_attestation", "scenario_keys": ["scenario"], **(step or {}),
            }] if steps else [],
        }

    def gate(self, cited: Any, *, absent: str = "", root: Path = ROOT, **work: Any) -> tuple[str, str]:
        """(verdict, reason) of the rule G3 applies, on one package, one run and one step."""
        records, nodes = self.work(cited, **work), {"wbs_nodes": [PACKAGE]}
        records.pop(absent, None)
        nodes.pop(absent, None)
        programme = {"projects": [{"id": "project-1", "key": "FIX"}]}
        failed, unknown = evaluator._accepted_wp_problems({}, nodes, programme, records, root, "FIX")
        verdict = evaluator.FAIL if failed else evaluator.UNKNOWN if unknown else evaluator.PASS
        return verdict, "; ".join(failed + unknown)

    def refuses(self, reason: str, cited: Any, verdict: str = "FAIL", **more: Any) -> None:
        got, said = self.gate(cited, **more)
        self.assertEqual(got, verdict, said)
        self.assertIn(reason, said)

    def evaluate(self, cited: Row) -> tuple[int, Row]:
        """The whole evaluator on a project that passes the other gates: exit code and G3."""
        project = fixture.build(Path(tempfile.mkdtemp(dir=self.tmp)), "green")
        path = project["data"] / "work.json"
        records = json.loads(path.read_text(encoding="utf-8"))
        path.write_text(json.dumps({**records, **self.work(cited)}), encoding="utf-8")
        done = fixture.run_eval(project)
        self.assertNotIn("Traceback", done.stderr)
        gates = json.loads(done.stdout)["projects"][fixture.KEY]["gates"]
        others = {gate: row["verdict"] for gate, row in gates.items() if gate != "G3"}
        self.assertEqual(set(others.values()), {"PASS"}, others)
        return done.returncode, gates["G3"]

    def test_a_cited_run_counts_only_when_an_executor_ran_the_scenario(self) -> None:
        """@verify=DODEV.1"""
        code, gate = self.evaluate({"run_id": uid("run")})
        self.assertEqual((code, gate["verdict"]), (0, "PASS"), gate)
        code, gate = self.evaluate({"run_id": uid("gone")})
        self.assertEqual((code, gate["verdict"]), (1, "FAIL"), gate)
        self.assertIn(f"cites run {uid('gone')!r} that is not in the snapshot's runs", gate["detail"])

        cited = {"run_id": uid("run")}
        named = f"cites run {uid('run')!r} "
        for action in ("ci.scenario_attestation", "media.run_gherkin"):
            self.assertEqual(self.gate(cited, step={"action": action}), ("PASS", ""))
        self.refuses(named + "that executed nothing", cited, steps=False)
        for name, step in NOT_EXECUTED.items():
            with self.subTest(step=name):
                self.refuses(named + "that did not execute the scenario", cited, step=step)
        for reason, run in (
            ("whose status is failed", {"status": "failed"}),
            ("that belongs to card 'card-2'", {"card_id": "card-2"}),
            ("pinned to spec version 2", {"work_package_spec_version": 2}),
            ("whose scenario_keys do not carry the scenario", {"scenario_keys": ["other"]}),
        ):
            with self.subTest(run=run):
                self.refuses(named + reason, cited, run=run)
        for name in ("wbs_nodes", "cards", "runs", "run_steps"):
            with self.subTest(absent=name):
                self.refuses(f"carries no {name} projection", cited, "UNKNOWN", absent=name)
        (self.tmp / "docs").mkdir(exist_ok=True)
        (self.tmp / "docs" / "SPEC.md").write_text("a tree without the executor list\n", encoding="utf-8")
        self.refuses("executors cannot be read", cited, "UNKNOWN", root=self.tmp)

    def test_a_cited_step_counts_only_when_it_is_that_execution(self) -> None:
        """@verify=DODEV.2"""
        code, gate = self.evaluate({"step_id": uid("step")})
        self.assertEqual((code, gate["verdict"]), (0, "PASS"), gate)
        code, gate = self.evaluate({"proof_id": uid("proof")})
        self.assertEqual((code, gate["verdict"]), (1, "FAIL"), gate)
        self.assertIn("is a certificate and not a recorded run", gate["detail"])

        cited = {"step_id": uid("step")}
        named = f"cites step {uid('step')!r} "
        self.assertEqual(self.gate(cited), ("PASS", ""))
        self.assertEqual(self.gate({**cited, "run_id": uid("run")}), ("PASS", ""))
        for name, step in NOT_EXECUTED.items():
            with self.subTest(step=name):
                self.refuses(named + "whose ", cited, step=step)
        self.refuses(
            f"that belongs to run {uid('run')!r}, not {uid('other')!r}", {**cited, "run_id": uid("other")}
        )
        self.refuses("is not in the snapshot's runs", cited, step={"run_id": uid("other")})
        self.refuses("that is not in the snapshot's run steps", {"step_id": uid("gone")})
        for reason, run in (
            ("whose status is failed", {"status": "failed"}),
            ("that belongs to card 'card-2'", {"card_id": "card-2"}),
            ("pinned to spec version 2", {"work_package_spec_version": 2}),
        ):
            with self.subTest(run=run):
                self.refuses(f"{named}on run {uid('run')!r} {reason}", cited, run=run)
        no_id = "no run_id or step_id that is a UUID"
        for reason, other in (
            (no_id, {"path": "docs/SPEC.md"}),
            (no_id, {"step_id": "step-1"}),
            ("is not a recorded run or step", ["docs/SPEC.md"]),
        ):
            with self.subTest(other=other):
                self.refuses(reason, other)
        for value in (False, None, "true", 1):
            with self.subTest(verified=value):
                self.refuses("is not verified", cited, verified=value)


if __name__ == "__main__":
    unittest.main(verbosity=2)
