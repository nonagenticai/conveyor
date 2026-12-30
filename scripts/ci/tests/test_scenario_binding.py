#!/usr/bin/env python3
"""test_scenario_binding — which helper scripts a scenario-run receipt binds (#4451).

`verify-project._bind_scripts` binds whole paths and imports at any depth, script names to depth 2,
and the verifier's own modules. It does not bind every helper; `LimitTests` shows what is left out.

  ProjectTests  for each tranche-0 project, on a copy of the repository's scripts: a change to any
                bound helper makes the receipt stale and names the helper; a receipt without a
                helper's digest is refused; six helpers are checked by name.
  LimitTests    a name at depth 3 is not bound and is reported; an unclear name is refused; the
                bound set is the same from git's file list and from the files themselves.

What really starts while scenarios run is checked by the producer on each recording
(scenario_runs_producer.sh, SRP.6). Needs no design pack, network or token; runs no scenario.

    python3 -I scripts/ci/tests/test_scenario_binding.py
"""

from __future__ import annotations

import importlib.util
import json
import shutil
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
# Helpers that a proof reaches by name, by a table or through the verifier's own modules.
NAMED_CASES = (
    ("REMED", "scripts/ci/queue_sweep.py"),
    ("REMED", "scripts/build-programme-plan.py"),
    ("BLOG-PROGRAMME", "scripts/ci/check-blog-plans.py"),
    ("BLOG-PROGRAMME", "scripts/model-artefacts.py"),
    ("GEMBA-WALK", "scripts/ci/claim_truth.py"),
    ("P0", "scripts/check-output-standard.py"),
)


def load(name: str, relative: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


verifier = load("verify_project_binding", "scripts/verify-project.py")
producer = load("scenario_runs_binding", "scripts/ci/scenario_runs.py")


def tranche_zero() -> list[str]:
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    return next(t["projects"] for t in plan["tranches"] if t.get("number") == 0)


class ProjectTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        folder = tempfile.TemporaryDirectory(prefix="scenario-binding-")
        cls.addClassCleanup(folder.cleanup)
        cls.copy = Path(folder.name).resolve()
        scripts = [f for files in verifier._script_index(ROOT).values() for f in files]
        manifests = [f"acceptance/programme/{key}.toml" for key in tranche_zero()]
        for relative in scripts + manifests:
            target = cls.copy / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / relative, target)

    def receipt(self, key: str) -> tuple[dict, dict, str]:
        """(a receipt with passed runs and the digests of now, the manifest, its path)."""
        relative = f"acceptance/programme/{key}.toml"
        manifest = tomllib.loads((self.copy / relative).read_text(encoding="utf-8"))
        runs = [{"id": row["id"], "command": row["command"]} for row in manifest["scenario"]]
        files = producer._scenario_files(self.copy, manifest, relative, runs)
        return {"project": key, "runs": runs, "scenario_files": files}, manifest, relative

    def problems(self, document: dict, manifest: dict, relative: str) -> list[str]:
        return verifier._scenario_files_problems(
            document, self.copy, manifest=manifest, manifest_relative=relative
        )

    def test_a_change_to_any_bound_helper_makes_the_receipt_stale(self) -> None:
        for key in tranche_zero():
            with self.subTest(project=key):
                document, manifest, relative = self.receipt(key)
                self.assertEqual(self.problems(document, manifest, relative), [])
                helpers = [name for name in document["scenario_files"] if name != relative]
                self.assertGreater(len(helpers), 1)
                before = {name: (self.copy / name).read_bytes() for name in helpers}
                try:
                    for name, content in before.items():
                        (self.copy / name).write_bytes(content + b"\n# changed\n")
                    found = self.problems(document, manifest, relative)
                finally:
                    for name, content in before.items():
                        (self.copy / name).write_bytes(content)
                self.assertEqual(
                    sorted(found),
                    sorted(
                        f"a scenario file has changed since the receipt was recorded: {name}"
                        for name in helpers
                    ),
                )

    def test_a_receipt_without_a_helper_is_refused(self) -> None:
        for key in tranche_zero():
            with self.subTest(project=key):
                document, manifest, relative = self.receipt(key)
                helpers = [name for name in document["scenario_files"] if name != relative]
                document["scenario_files"] = {relative: document["scenario_files"][relative]}
                found = "\n".join(self.problems(document, manifest, relative))
                for name in helpers:
                    self.assertIn(f"omits required scenario command file: {name} ", found)

    def test_each_named_helper_is_bound(self) -> None:
        for key, helper in NAMED_CASES:
            with self.subTest(project=key, helper=helper):
                document, manifest, relative = self.receipt(key)
                path = self.copy / helper
                before = path.read_bytes()
                try:
                    path.write_bytes(before + b"\nraise SystemExit(1)\n")
                    found = self.problems(document, manifest, relative)
                finally:
                    path.write_bytes(before)
                self.assertEqual(
                    found, [f"a scenario file has changed since the receipt was recorded: {helper}"]
                )

    def test_git_and_the_file_system_give_the_same_set(self) -> None:
        """The copy has no .git: a recording depends on the committed files, not on the machine."""
        for key in tranche_zero():
            with self.subTest(project=key):
                document, manifest, relative = self.receipt(key)
                runs = document["runs"]
                here = producer._scenario_files(ROOT, manifest, relative, runs)
                self.assertEqual(here, document["scenario_files"])


class LimitTests(unittest.TestCase):
    def bind(self, files: dict[str, str], **options):
        with tempfile.TemporaryDirectory(prefix="scenario-limit-") as folder:
            root = Path(folder).resolve()
            for name, text in files.items():
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text(text, encoding="utf-8")
            return verifier._bind_scripts(root, ["scripts/proof.sh"], **options)

    def test_a_name_at_depth_three_is_not_bound_and_is_reported(self) -> None:
        chain = {
            "scripts/proof.sh": 'x="one.py"\n',
            "scripts/ci/one.py": 'NAME = "two.sh"\n',
            "scripts/ci/two.sh": "run three.py\n",
            "scripts/ci/three.py": "# four.py\n",
            "scripts/ci/four.py": "",
        }
        bound, unclear, unbound = self.bind(chain, deeper=True)
        self.assertEqual(bound, ["scripts/ci/one.py", "scripts/ci/two.sh"])
        self.assertEqual((unclear, unbound), ([], ["scripts/ci/three.py"]))
        # A whole path is followed at any depth.
        chain["scripts/ci/one.py"] = "import two\n"
        chain["scripts/ci/two.py"] = "import three\n"
        self.assertIn("scripts/ci/three.py", self.bind(chain | {"scripts/proof.sh": "scripts/ci/one.py\n"})[0])

    def test_an_unclear_name_asks_for_the_whole_path(self) -> None:
        files = {"scripts/proof.sh": "x.sh\n", "scripts/a/x.sh": "", "scripts/b/x.sh": ""}
        bound, unclear, _unbound = self.bind(files)
        self.assertEqual(bound, [])
        self.assertEqual(len(unclear), 1)
        for part in ("scripts/a/x.sh", "scripts/b/x.sh", "write the whole path"):
            self.assertIn(part, unclear[0])
        bound, unclear, _unbound = self.bind(files | {"scripts/proof.sh": '"$here/a/x.sh"\n'})
        self.assertEqual((bound, unclear), (["scripts/a/x.sh"], []))

    def test_the_verifier_modules_are_the_ones_it_loads(self) -> None:
        lines = (ROOT / "scripts" / "verify-project.py").read_text(encoding="utf-8")
        index = verifier._script_index(ROOT)
        loaded = {
            path
            for one, many in verifier._PYTHON_IMPORT_RE.findall(lines)
            for name in [one or many.split()[0]]
            for path in index.get(f"{name}.py", [])
        } | {
            f"scripts/ci/{name}"
            for name in verifier.re.findall(r'ROOT / "scripts" / "ci" / "(\w+\.py)"', lines)
        }
        self.assertEqual(loaded, set(verifier._VERIFIER_MODULES))


if __name__ == "__main__":
    unittest.main(verbosity=2)
