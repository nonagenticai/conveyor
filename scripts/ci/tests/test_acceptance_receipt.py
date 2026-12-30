#!/usr/bin/env python3
"""test_acceptance_receipt — the controls of scripts/ci/acceptance_receipt.py (#4451).

A project scenario must accept a consistent receipt of either verdict and refuse an inconsistent
one. This file proves both, on the installed design-pack snapshot:

  ReceiptControls   the shared rule: a consistent green and a consistent red receipt pass for each
                    project; every altered receipt, and an altered scenario-runs.json, is refused.
  ScenarioControls  the scenario tests themselves use the rule and require no verdict.
  PackFreeControls  the part that needs no design pack; ci_wiring.sh runs it on every pull request.

The pr-contract job, which has the design pack, runs the whole file.

    python3 -I scripts/ci/tests/test_acceptance_receipt.py
    python3 -I scripts/ci/tests/test_acceptance_receipt.py PackFreeControls
    python3 -I scripts/ci/tests/test_acceptance_receipt.py --matrix [KEY …]

The second form runs every scenario test against every receipt of the matrix. It runs the real gate
scripts and is slow, so it is a proof to repeat after a change here, not a part of the default run.

The green receipts are made by the verifier's own run_project with its snapshot checks answering
"pass": no project is green on the current snapshot. The red ones are what run_project computes.
"""

from __future__ import annotations

import ast
import copy
import importlib.util
import json
import subprocess
import sys
import tempfile
import types
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import acceptance_receipt as ar  # noqa: E402

# project → (audit test file, the tests that read the project's own receipt)
READERS = {
    "BLOG-PROGRAMME": ("blog_programme", ("test_manifest_discharges_the_gate", "test_live_status_held_open_with_gaps_recorded")),
    "DESIGN-PUBLISH": ("design_publish", ("test_manifest_discharges_the_gate", "test_live_status_held_open_with_gaps_recorded")),
    "GEMBA-WALK": ("gemba_walk", ("test_live_status_is_closed_only_when_p1_and_p2_pass",)),
    "M0": ("m0", ("test_declared_gate_is_discharged_by_an_executable_check", "test_live_status_matches_measured_delivery")),
    "P0": ("p0", ("test_declared_gate_is_discharged_by_an_executable_check", "test_live_status_matches_measured_delivery")),
    "S00": ("s00", ("test_s00_1_declared_gate_is_discharged_by_an_executable_check", "test_s00_3_live_status_is_corrected_to_the_measured_state")),
    "S01": ("s01", ("test_s01_1_declared_gate_is_discharged_by_an_executable_check", "test_s01_3_live_status_is_corrected_to_the_measured_state")),
    "SPEC-V2": ("spec_v2", ("test_declared_gate_is_discharged_by_an_executable_check", "test_live_status_matches_measured_delivery")),
    "T0": ("t0", ("test_live_status_matches_measured_delivery",)),
    "T13": ("t13", ("test_declared_gate_is_discharged_by_an_executable_check", "test_live_status_matches_measured_delivery")),
    "T2": ("t2", ("test_t2_1_capability_check_discharges_declared_gate", "test_t2_3_status_matches_measured_truth")),
    "T3": ("t3", ("test_t3_1_declared_gate_is_discharged_by_an_executable_check", "test_t3_3_live_status_matches_measured_delivery")),
    "WEBSITE-PROSPECTS": ("website_prospects", ("test_declared_gate_is_discharged_by_an_executable_check", "test_live_status_matches_measured_delivery")),
}
PROJECT_ROW = ar.project_row
COMPILED: dict[Path, types.CodeType] = {}
SNAPSHOTS: dict[Path, object] = {}


def fast_load(root: Path = ROOT):
    """The real verifier, compiled once, with the installed snapshot read once for the whole run.

    Each replay still gets its own module and its own snapshot object; only the parsed files are
    shared, and the verifier does not change those.
    """
    path = root / "scripts" / "verify-project.py"
    if path not in COMPILED:
        COMPILED[path] = compile(path.read_bytes(), str(path), "exec")
    module = types.ModuleType("verify_project_replay")
    module.__file__ = str(path)
    exec(COMPILED[path], module.__dict__)  # noqa: S102 — the repository's own verifier
    read = module.Snapshot

    def snapshot(path):
        path = Path(path).resolve()
        if path not in SNAPSHOTS:
            SNAPSHOTS[path] = read(path)
        shared = read.__new__(read)
        shared.__dict__.update(SNAPSHOTS[path].__dict__)
        return shared

    module.Snapshot = snapshot
    return module


def verifier_with_passing_checks(root: Path = ROOT):
    module = fast_load(root)
    for name in list(module.CHECKS):
        module.CHECKS[name] = lambda *_args: (True, "control: passes")
    return module


class World:
    """One consistent receipt and the surroundings it is consistent with."""

    def __init__(self, key: str, verdict: str, failing: str = "") -> None:
        self.key, self.verdict = key, verdict
        manifest = ar.load_manifest(key)
        committed = json.loads(
            (ROOT / "docs" / "evidence" / "rework" / f"{key}.json").read_text(encoding="utf-8")
        )
        old = {row["id"]: row for row in committed["checks"]}
        rows = []
        for identifier, check in ar._manifest_checks(manifest):
            if ar._is_command(check):
                rows.append(
                    {
                        "id": identifier,
                        "exit": int(identifier == failing),
                        "detail": f"exit {int(identifier == failing)}",
                        "stdout": (old.get(identifier) or {}).get("stdout") or "",
                        "stderr": "",
                    }
                )
        taken = json.loads(
            (ROOT / "docs" / "design" / "data" / "manifest.json").read_text(encoding="utf-8")
        )["generated_at"]
        seed = {
            "checks": rows,
            "generated_at": (datetime.fromisoformat(taken) + timedelta(hours=1)).isoformat(),
        }
        with self.surroundings():
            self.receipt = ar.replay(key, seed, manifest, verifier=ar.load_verifier())
        # The replay leaves out the content digests; a real recording carries them.
        for row in self.receipt["checks"]:
            if "content" in (old.get(row["id"]) or {}):
                row["content"] = old[row["id"]]["content"]
        assert self.receipt["verdict"] == verdict, (key, self.receipt["failures"])

    # The controls do not depend on which projects the installed snapshot has closed.
    status = "active"

    def surroundings(self):
        changed = {"claim_row": self._claim, "project_row": self._row}
        if self.verdict == "green":
            changed["load_verifier"] = verifier_with_passing_checks
        return mock.patch.multiple(ar, **changed)

    def _row(self, key: str, root: Path = ROOT) -> dict:
        return dict(PROJECT_ROW(key, root), status=self.status)

    def _claim(self, key: str, root: Path = ROOT) -> dict:
        reason = "" if self.verdict == "green" else f"{ar.RED_CLAIM}: control"
        return {"id": f"project:{key}", "verdict": "UNPROVEN", "reason": reason}

    def problems(self, receipt) -> list[str]:
        with self.surroundings():
            return ar.receipt_problems(self.key, receipt)

    def altered(self, change) -> dict:
        receipt = copy.deepcopy(self.receipt)
        change(receipt)
        return receipt


def fail_a_check(receipt: dict) -> None:
    receipt["checks"][0].update(result="fail", detail="control")


def drop_a_check(receipt: dict) -> None:
    del receipt["checks"][1]


def drop_the_failures(receipt: dict) -> None:
    receipt["failures"] = []


def hide_a_failure(receipt: dict) -> None:
    row = next(r for r in receipt["checks"] if r["result"] == "fail" and r["id"] != "gate")
    row["result"] = "pass"
    receipt["failures"] = [f for f in receipt["failures"] if not f.startswith(row["id"] + " ")]


def invent_a_failure(receipt: dict) -> None:
    row = next(r for r in receipt["checks"] if r["result"] == "pass")
    row.update(result="fail", detail="invented")
    receipt["failures"].append(f"{row['id']} ({row['severity']}): invented")


def reword_a_failure(receipt: dict) -> None:
    receipt["failures"][0] = receipt["failures"][0][:20] + " something else"


def omit_one_failure(receipt: dict) -> None:
    receipt["failures"].pop(0)


def claim_green(receipt: dict) -> None:
    receipt.update(verdict="green", failures=[])
    for row in receipt["checks"]:
        row["result"] = "pass"


# name → (verdict of the world, alteration)
MATRIX = {
    "green, one failed check": ("green", fail_a_check),
    "green, one missing check": ("green", drop_a_check),
    "red, no failures": ("red", drop_the_failures),
    "red, a missing check": ("red", drop_a_check),
    "red, a hidden failure": ("red", hide_a_failure),
    "red, an invented failure": ("red", invent_a_failure),
    "red, another reason": ("red", reword_a_failure),
    "red, one failure omitted": ("red", omit_one_failure),
    "red, rewritten to green": ("red", claim_green),
}
# Refused before the replay starts.
QUICK = tuple(MATRIX)[:4]
WORLDS: dict[tuple[str, str], World] = {}


def world(key: str, verdict: str) -> World:
    if (key, verdict) not in WORLDS:
        WORLDS[key, verdict] = World(key, verdict)
    return WORLDS[key, verdict]


class PackBound(unittest.TestCase):
    """Controls on the installed design pack."""

    @classmethod
    def setUpClass(cls) -> None:
        ar.ensure_design_pack()
        cls.enterClassContext(mock.patch.object(ar, "load_verifier", fast_load))


class ReceiptControls(PackBound):
    def test_a_consistent_receipt_passes_with_either_verdict(self) -> None:
        for key in READERS:
            for verdict in ("green", "red"):
                with self.subTest(project=key, verdict=verdict):
                    subject = world(key, verdict)
                    self.assertEqual(subject.problems(subject.receipt), [])

    def test_every_altered_receipt_is_refused(self) -> None:
        for key in READERS:
            for name, (verdict, change) in MATRIX.items():
                # The rule is one function; the slow replay cases need three projects, not twelve.
                if name not in QUICK and key not in ("BLOG-PROGRAMME", "GEMBA-WALK", "P0"):
                    continue
                with self.subTest(project=key, receipt=name):
                    subject = world(key, verdict)
                    self.assertTrue(subject.problems(subject.altered(change)))

    def test_an_earlier_or_foreign_recording_is_refused(self) -> None:
        subject = world("GEMBA-WALK", "red")
        command = next(i for i, r in enumerate(subject.receipt["checks"]) if r.get("command"))
        for name, change in {
            "another snapshot": lambda r: r["snapshot"].update(git_sha="a" * 40),
            "another command": lambda r: r["checks"][command].update(command="true"),
            "another project": lambda r: r.update(project="T3"),
            "a partial run": lambda r: r.update(kind="command"),
            "another gate": lambda r: r.update(gate="something"),
            "before the snapshot": lambda r: r.update(generated_at="2026-12-01T00:00:00+00:00"),
            "the future": lambda r: r.update(
                generated_at=(datetime.now(timezone.utc) + timedelta(days=1)).isoformat()
            ),
            "a check twice": lambda r: r["checks"].append(dict(r["checks"][0])),
            "a check of no manifest": lambda r: r["checks"].append(
                dict(r["checks"][0], id="GEMBA-WALK-extra")
            ),
            "a failed command recorded as pass": lambda r: r["checks"][command].update(exit=1),
            "another severity": lambda r: r["checks"][0].update(severity="P2"),
        }.items():
            with self.subTest(receipt=name):
                self.assertTrue(subject.problems(subject.altered(change)))
        self.assertTrue(subject.problems([]))

    def test_the_claim_must_agree_with_the_verdict(self) -> None:
        for verdict, row in (
            ("red", {"verdict": "PROVEN", "reason": ""}),
            ("green", {"verdict": "UNPROVEN", "reason": f"{ar.RED_CLAIM}: x"}),
            ("red", None),
        ):
            with self.subTest(verdict=verdict, claim=row):
                subject = world("P0", verdict)
                with mock.patch.object(subject, "_claim", lambda *_a, _row=row, **_k: _row):
                    self.assertTrue(subject.problems(subject.receipt))

    def test_a_project_that_the_snapshot_lacks_is_refused_with_that_reason(self) -> None:
        subject = world("P0", "red")
        with mock.patch.object(ar, "in_snapshot", lambda *_a: False):
            problems = subject.problems(subject.receipt)
        self.assertEqual(len(problems), 1)
        self.assertIn("has no project P0, so no receipt of P0 can be judged", problems[0])

    def test_a_closed_row_refuses_an_own_failure(self) -> None:
        subject = world("P0", "red")
        with mock.patch.object(subject, "status", "closed"):
            self.assertTrue(
                any("closed while" in p for p in subject.problems(subject.receipt))
            )

    def _coverage_world(self, tmp: Path, change=None):
        """A tree whose scenario runs all pass at HEAD, then optionally one changed value."""
        key = "GEMBA-WALK"
        manifest = ar.load_manifest(key)
        spec = importlib.util.spec_from_file_location(
            "scenario_runs_control", ROOT / "scripts" / "ci" / "scenario_runs.py"
        )
        producer = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(producer)
        relative = f"acceptance/programme/{key}.toml"
        runs = [
            {
                "id": row["id"],
                "status": "passed",
                "exit": 0,
                "command": row["command"],
                "scenario_keys": [row["id"]],
            }
            for row in manifest["scenario"]
        ]
        document = {
            "schema": producer.SCHEMA,
            "project": key,
            "snapshot": {"git_sha": producer._snapshot_sha(ROOT, None)},
            "runs": runs,
            "recorded_at": "2026-12-30T00:00:00Z",
            "source_sha": producer._source_sha(ROOT, None),
            "scenario_files": producer._scenario_files(ROOT, manifest, relative, runs),
        }
        if change:
            change(document)
        evidence = tmp / "docs" / "evidence" / "rework" / key
        evidence.mkdir(parents=True, exist_ok=True)
        (evidence / "scenario-runs.json").write_text(json.dumps(document), encoding="utf-8")
        return document

    def test_a_changed_scenario_run_contradicts_the_recorded_scope_coverage(self) -> None:
        key = "GEMBA-WALK"
        with tempfile.TemporaryDirectory(prefix="receipt-coverage-") as name:
            tmp = Path(name).resolve()
            for entry in ROOT.iterdir():
                if entry.name not in ("docs", ".git"):
                    (tmp / entry.name).symlink_to(entry)
            (tmp / "docs" / "evidence" / "rework").mkdir(parents=True)

            def load(root: Path = ROOT):
                module = fast_load(root)
                load_receipt = module._load_evidence_receipt

                def redirected(snapshot, relative, label):
                    if relative != f"docs/evidence/rework/{key}/scenario-runs.json":
                        return load_receipt(snapshot, relative, label)
                    path = tmp / relative
                    return json.loads(path.read_text(encoding="utf-8")), relative, None

                module._load_evidence_receipt = redirected
                return module

            with mock.patch.object(ar, "load_verifier", load):
                self._coverage_world(tmp)
                subject = World(key, "red")
                rows = {row["id"]: row for row in subject.receipt["checks"]}
                self.assertEqual(
                    rows["GEMBA-WALK-scope-coverage"]["result"], "pass",
                    rows["GEMBA-WALK-scope-coverage"]["detail"],
                )
                self.assertEqual(subject.problems(subject.receipt), [])
                for title, change in {
                    "a failed run": lambda d: d["runs"][0].update(status="failed", exit=1),
                    "a missing run": lambda d: d["runs"].pop(),
                    "another digest": lambda d: d["scenario_files"].update(
                        {next(iter(d["scenario_files"])): "sha256:" + "0" * 64}
                    ),
                    "another snapshot": lambda d: d["snapshot"].update(git_sha="b" * 40),
                }.items():
                    with self.subTest(scenario_runs=title):
                        self._coverage_world(tmp, change)
                        problems = subject.problems(subject.receipt)
                        self.assertTrue(
                            any("hides a failure of GEMBA-WALK-scope-coverage" in p for p in problems),
                            problems,
                        )

    def test_the_scope_map_is_judged_without_the_runs(self) -> None:
        self.assertEqual(ar.scope_map_problems("GEMBA-WALK"), [])
        manifest = ar.load_manifest("GEMBA-WALK")
        manifest["scenario"] = manifest["scenario"][:1]
        with mock.patch.object(ar, "load_manifest", lambda *_a, **_k: manifest):
            self.assertTrue(ar.scope_map_problems("GEMBA-WALK"))


def load_audit(name: str):
    path = ROOT / "scripts" / "ci" / "tests" / f"test_audit_{name}.py"
    spec = importlib.util.spec_from_file_location(f"audit_{name}_control", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def outcome(module, method: str, subject: World, receipt: dict) -> list[str]:
    """Run one scenario test against `receipt`; its failure texts, [] when it passed."""
    case = next(
        value
        for value in vars(module).values()
        if isinstance(value, type) and issubclass(value, unittest.TestCase) and hasattr(value, method)
    )
    with tempfile.TemporaryDirectory(prefix="receipt-scenario-") as tmp:
        path = Path(tmp) / f"{subject.key}.json"
        path.write_text(json.dumps(receipt), encoding="utf-8")
        result = unittest.TestResult()
        with mock.patch.object(module, "RECEIPT", path), subject.surroundings():
            case(method).run(result)
    if result.testsRun != 1 or result.skipped:
        raise AssertionError(f"{subject.key} {method} did not run")
    return [text for _case, text in result.failures + result.errors]


class ScenarioControls(PackBound):
    def test_each_status_scenario_refuses_an_incomplete_green_receipt(self) -> None:
        for key, (name, methods) in READERS.items():
            with self.subTest(project=key, test=methods[-1]):
                subject = world(key, "green")
                texts = outcome(
                    load_audit(name), methods[-1], subject, subject.altered(drop_a_check)
                )
                self.assertTrue(any("lacks the manifest check" in text for text in texts), texts)

    def test_a_failed_own_gate_is_a_true_receipt_and_a_failed_scenario(self) -> None:
        """The audit accepts the consistent red receipt; the project's own scenario refuses it."""
        for key, gate in (("S00", "S00-parity-gate"), ("S01", "S01-decision-record")):
            name, methods = READERS[key]
            module = load_audit(name)
            with self.subTest(project=key):
                subject = World(key, "red", failing=gate)

                def hide_the_gate(receipt: dict, gate: str = gate) -> None:
                    row = next(row for row in receipt["checks"] if row["id"] == gate)
                    row.update(result="pass")

                for method in methods:
                    self.assertEqual(outcome(module, method, subject, subject.receipt), [])
                    self.assertTrue(
                        outcome(module, method, subject, subject.altered(hide_the_gate))
                    )
                with mock.patch.object(subject, "status", "closed"):
                    self.assertTrue(outcome(module, methods[-1], subject, subject.receipt))
            for code in (0, 1):
                with self.subTest(project=key, gate_exit=code):
                    real = module.run

                    def answered(command, *args, _code=code, _real=real, **kwargs):
                        if "--snapshot" in command:
                            return subprocess.CompletedProcess(command, _code, "", "control")
                        return _real(command, *args, **kwargs)

                    result = unittest.TestResult()
                    with mock.patch.object(module, "run", answered), mock.patch.object(
                        ar, "load_verifier", verifier_with_passing_checks
                    ):
                        module.OwnGate("test_own_gate_passes").run(result)
                    self.assertEqual((result.testsRun, result.wasSuccessful()), (1, code == 0))


class PackFreeControls(unittest.TestCase):
    """No replay and no snapshot: `install=False` where no pack is installed."""

    def test_a_scenario_failure_is_not_an_own_failure(self) -> None:
        manifest = ar.load_manifest("P0")
        rows = [
            {"id": "P0-scope-coverage", "check": "scope_coverage", "result": "fail"},
            {
                "id": "P0-scenario-proof",
                "command": "bash scripts/ci/tests/p0_programme_definition_proof.sh",
                "result": "fail",
            },
            {"id": "gate", "result": "fail"},
            {"id": "closed-on-red", "result": "fail"},
        ]
        self.assertEqual(ar.own_failures("P0", {"checks": rows}, manifest=manifest), [])
        rows.append({"id": "P0-wsjf", "check": "wsjf", "result": "fail"})
        self.assertEqual(ar.own_failures("P0", {"checks": rows}, manifest=manifest), ["P0-wsjf"])

    def test_completeness_and_arithmetic_are_judged_without_a_pack(self) -> None:
        manifest = ar.load_manifest("T0")
        pin = json.loads(
            (ROOT / "docs" / "evidence" / "design-pack-snapshot-pin.json").read_text("utf-8")
        )
        receipt = {
            "schema": ar.SCHEMA,
            "project": "T0",
            "kind": "all",
            "manifest": "acceptance/programme/T0.toml",
            "gate": manifest["project"]["gate"],
            "generated_at": datetime.now(timezone.utc).isoformat(),
            "snapshot": {"git_sha": "a" * 40, "generated_at": pin["generated_at"]},
            "verdict": "green",
            "failures": [],
            "checks": [
                {"id": name, "result": "pass", "command": check.get("command")}
                for name, check in ar._manifest_checks(manifest)
            ],
        }

        def red(document: dict) -> None:
            fail_a_check(document)
            document.update(verdict="red", failures=["T0-project (P0): control"])

        def judged(change) -> list[str]:
            document = copy.deepcopy(receipt)
            change(document)
            with mock.patch.object(ar, "has_design_pack", lambda *_a: False):
                return ar.receipt_problems("T0", document, install=False)

        self.assertEqual(judged(lambda _d: None), [])
        self.assertEqual(judged(red), [])
        for title, change in {
            "one failed check": fail_a_check,
            "one missing check": drop_a_check,
            "red without failures": lambda d: (red(d), drop_the_failures(d)),
            "red without a failed check": lambda d: d.update(verdict="red", failures=["x"]),
            "another snapshot": lambda d: d["snapshot"].update(generated_at="2026-12-01T00:00:00Z"),
            "no snapshot sha": lambda d: d["snapshot"].pop("git_sha"),
        }.items():
            with self.subTest(receipt=title):
                self.assertTrue(judged(change))

    def test_each_reader_asserts_the_shared_rule(self) -> None:
        """The gate scenarios run their real gate script first, so here only their source is read."""
        for key, (name, methods) in READERS.items():
            path = ROOT / "scripts" / "ci" / "tests" / f"test_audit_{name}.py"
            functions = {
                node.name: ast.unparse(node)
                for node in ast.walk(ast.parse(path.read_text(encoding="utf-8")))
                if isinstance(node, ast.FunctionDef)
            }
            for method in methods:
                with self.subTest(project=key, test=method):
                    self.assertRegex(
                        functions[method],
                        r"self\.assertEqual\(acceptance_receipt\.receipt_problems\([^)]*, receipt(, install=False)?\),? \[\]\)",
                    )
                    self.assertNotRegex(functions[method], r"""receipt(\.get\(|\[)['"]verdict""")


def matrix(selected: list[str]) -> int:
    """Every scenario test against every receipt; the consistent two must pass, the rest fail.

    A repository command with the same arguments is run once: its result does not depend on the
    receipt. Commands on a temporary directory always run.
    """
    ar.ensure_design_pack()
    ar.load_verifier = fast_load
    real_run, seen = subprocess.run, {}

    def run_once(command, *args, **kwargs):
        name = repr((command, sorted((k, str(v)) for k, v in kwargs.items())))
        outside = name.replace(str(ROOT), "")  # the checkout itself may be a temporary directory
        if tempfile.gettempdir() in outside or "/tmp" in outside or args or "input" in kwargs:
            return real_run(command, *args, **kwargs)
        if name not in seen:
            seen[name] = real_run(command, *args, **kwargs)
        return seen[name]

    bad = 0
    with mock.patch.object(subprocess, "run", run_once):
        for key, (name, methods) in READERS.items():
            if selected and key not in selected:
                continue
            module = load_audit(name)
            for method in methods:
                cases = [(f"consistent {v}", v, lambda _r: None, False) for v in ("green", "red")]
                cases += [(title, v, change, True) for title, (v, change) in MATRIX.items()]
                for title, verdict, change, refuse in cases:
                    subject = world(key, verdict)
                    texts = outcome(module, method, subject, subject.altered(change))
                    good = bool(texts) == refuse
                    bad += not good
                    print(
                        f"{'ok' if good else 'WRONG'}: {key} {method}: {title}: "
                        f"{'refused' if texts else 'accepted'}",
                        flush=True,
                    )
                    if not good and texts:
                        print(texts[0][-900:], flush=True)
    return 1 if bad else 0


if __name__ == "__main__":
    if sys.argv[1:2] == ["--matrix"]:
        sys.exit(matrix(sys.argv[2:]))
    unittest.main(verbosity=2)
