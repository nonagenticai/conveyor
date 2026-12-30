#!/usr/bin/env python3
"""Acceptance tests for requirements several tranche-0 work packages share (conveyor#4590).

Each test runs the shipped command on an input that satisfies the requirement and on inputs that
break it. Offline: no database, no network, no compile. SHACC.3 is the exception by nature: its
subject is the specification's own text, so it compares statements and mutates copies of them.

  @verify=SHACC.1  the output standard cannot claim or drop an excluded Large Solution concept
  @verify=SHACC.3  SPEC_V2 §8.2, §8.6 and D79 agree with the concept map on that exclusion
  @verify=SHACC.4  a role that owns two databases is refused
  @verify=SHACC.5  a login that can reach a second database is refused

Run one scenario with `bash scripts/ci/tests/shared_acceptance_rules.sh SHACC.4`.
"""

from __future__ import annotations

import copy
import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from collections.abc import Callable
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[3]
STANDARD = ROOT / "seed" / "output-standard.json"
STANDARD_CHECK = ROOT / "scripts" / "check-output-standard.py"
SPEC = ROOT / "docs" / "SPEC_V2.md"
LOGIN_AUDIT = ROOT / "scripts" / "ci" / "db_login_ownership.py"
CONCEPTS = ("solution_train", "solution_intent", "supplier_coordination")
TERMS = ("solution train", "solution intent", "supplier coordination")

Concepts = list[dict[str, Any]]


def run(*command: str) -> tuple[int, str]:
    done = subprocess.run(
        [sys.executable, "-I", *command], capture_output=True, text=True, check=False
    )
    return done.returncode, done.stdout + done.stderr


class LargeSolutionStandard(unittest.TestCase):
    """@verify=SHACC.1"""

    def check(self, change: Callable[[Concepts], Concepts]) -> tuple[int, str]:
        standard = json.loads(STANDARD.read_text(encoding="utf-8"))
        standard["standards"]["concepts"] = change(standard["standards"]["concepts"])
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "seed").mkdir()
            (root / "scripts").mkdir()
            shutil.copy(STANDARD_CHECK, root / "scripts")
            (root / "seed" / STANDARD.name).write_text(json.dumps(standard), encoding="utf-8")
            return run(str(root / "scripts" / STANDARD_CHECK.name))

    def test_the_committed_standard_passes(self) -> None:
        code, output = self.check(lambda concepts: concepts)
        self.assertEqual(code, 0, output)

    def test_an_excluded_concept_cannot_be_claimed_as_implemented(self) -> None:
        for key in CONCEPTS:

            def claim(concepts: Concepts, key: str = key) -> Concepts:
                for concept in concepts:
                    if concept["key"] == key:
                        concept.pop("reason")
                        concept.update(status="implemented", implementation={"table": "project"})
                return concepts

            with self.subTest(key):
                code, output = self.check(claim)
                self.assertEqual(code, 1, output)
                self.assertIn(f"concept '{key}' must stay excluded", output)

    def test_an_excluded_concept_cannot_be_dropped(self) -> None:
        for key in CONCEPTS:

            def drop(concepts: Concepts, key: str = key) -> Concepts:
                return [concept for concept in concepts if concept["key"] != key]

            with self.subTest(key):
                code, output = self.check(drop)
                self.assertEqual(code, 1, output)
                self.assertIn(f"concept '{key}' is missing", output)


def states_exclusion(text: str) -> bool:
    """Whether one sentence of `text` says that all three concepts are excluded."""
    for sentence in re.split(r"(?<=[.;]) ", " ".join(text.split())):
        plain = sentence.replace("**", "").lower()
        if (
            all(term in plain for term in TERMS)
            and re.search(r"\b(excluded|deliberate exclusion)\b", plain)
            and not re.search(r"\b(not|no longer|never)\b[^,;]*\b(excluded|exclusion)\b", plain)
        ):
            return True
    return False


def exclusion_gaps(spec: str, standard: dict[str, Any]) -> list[str]:
    """The places that do not say the three Large Solution concepts are excluded."""
    section: list[str] = []
    inside = False
    rows = {"§8.2": "", "D79": ""}
    for line in spec.splitlines():
        if line.startswith("#"):
            inside = line.startswith("### 8.6 ")
        elif inside:
            section.append(line)
        if line.startswith("| Large Solution |"):
            rows["§8.2"] = line
        elif line.startswith("| **D79** |"):
            rows["D79"] = line
    places = {"§8.2": rows["§8.2"], "§8.6": "\n".join(section), "D79": rows["D79"]}
    gaps = [place for place, text in places.items() if not states_exclusion(text)]
    excluded = {
        concept["key"]
        for concept in standard["standards"]["concepts"]
        if concept["status"] == "excluded"
    }
    return gaps + [key for key in CONCEPTS if key not in excluded]


class LargeSolutionSpecification(unittest.TestCase):
    """@verify=SHACC.3"""

    def setUp(self) -> None:
        self.spec = SPEC.read_text(encoding="utf-8")
        self.standard = json.loads(STANDARD.read_text(encoding="utf-8"))

    def without_row(self, prefix: str) -> str:
        return "\n".join(row for row in self.spec.splitlines() if not row.startswith(prefix))

    def replaced(self, old: str, new: str) -> str:
        self.assertEqual(self.spec.count(old), 1, f"the control needs exactly one {old!r}")
        return self.spec.replace(old, new)

    def test_the_specification_and_the_map_agree(self) -> None:
        self.assertEqual(exclusion_gaps(self.spec, self.standard), [])

    def test_removing_or_reversing_one_statement_is_named(self) -> None:
        row_82 = "| Large Solution | **excluded** — solution trains"
        in_86 = "is a deliberate exclusion for a"
        in_d79 = "supplier coordination) is excluded as correct scoping"
        cases = [
            ("§8.2", self.without_row("| Large Solution |")),
            ("§8.2", self.replaced(row_82, "| Large Solution | **implemented** — solution trains")),
            ("§8.2", self.replaced(row_82, "| Large Solution | **excluded** — trains")),
            ("§8.6", self.replaced(in_86, "is in scope for a")),
            ("§8.6", self.replaced("### 8.6 What is not claimed", "### 8.7 What is not claimed")),
            ("D79", self.without_row("| **D79** |")),
            ("D79", self.replaced(in_d79, "supplier coordination) is no longer excluded")),
        ]
        for number, (place, spec) in enumerate(cases):
            with self.subTest(place, case=number):
                self.assertEqual(exclusion_gaps(spec, self.standard), [place])

    def test_a_map_that_disagrees_is_named(self) -> None:
        for key in CONCEPTS:
            standard = copy.deepcopy(self.standard)
            for concept in standard["standards"]["concepts"]:
                if concept["key"] == key:
                    concept["status"] = "implemented"
            with self.subTest(key):
                self.assertEqual(exclusion_gaps(self.spec, standard), [key])


def role(
    name: str, *connects: str, superuser: bool = False, can_login: bool = True
) -> dict[str, Any]:
    return {
        "name": name,
        "superuser": superuser,
        "can_login": can_login,
        "connects": list(connects),
    }


class LoginAudit(unittest.TestCase):
    """The shared fixture: two services, one with a migrating and a serving login."""

    def setUp(self) -> None:
        self.catalogue: dict[str, Any] = {
            "schema": "db-login-catalogue/v1",
            "databases": [
                {"name": "alpha", "owner": "alpha_owner"},
                {"name": "beta", "owner": "beta_owner"},
            ],
            "roles": [
                role("alpha_owner", "alpha"),
                role("alpha_serve", "alpha"),
                role("beta_owner", "beta"),
                role("admin", "alpha", "beta", superuser=True),
            ],
        }

    def audit(self, exceptions: list[dict[str, Any]] | None = None) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as directory:
            catalogue = Path(directory) / "catalogue.json"
            catalogue.write_text(json.dumps(self.catalogue), encoding="utf-8")
            command = [str(LOGIN_AUDIT), "--catalogue", str(catalogue)]
            if exceptions is not None:
                approved = Path(directory) / "exceptions.json"
                document = {"schema": "db-login-exceptions/v1", "exceptions": exceptions}
                approved.write_text(json.dumps(document), encoding="utf-8")
                command += ["--exceptions", str(approved)]
            return run(*command)

    def add_database(self, name: str, owner: str) -> None:
        self.catalogue["databases"].append({"name": name, "owner": owner})


class LoginOwnsOneDatabase(LoginAudit):
    """@verify=SHACC.4"""

    def exception(self, **change: Any) -> dict[str, Any]:
        row = {
            "role": "alpha_owner",
            "databases": ["alpha", "gamma"],
            "approved_by": "owner",
            "decided_on": "2026-12-30",
            "reason": "fixture",
        }
        return {key: value for key, value in {**row, **change}.items() if value is not None}

    def test_separate_owners_pass_and_the_superuser_is_listed(self) -> None:
        code, output = self.audit()
        self.assertEqual(code, 0, output)
        self.assertIn("outside the rule (superuser): admin", output)

    def test_a_role_that_owns_two_databases_is_named(self) -> None:
        self.add_database("gamma", "alpha_owner")
        code, output = self.audit()
        self.assertEqual(code, 1, output)
        self.assertIn("FINDING owns_many: alpha_owner -> alpha, gamma", output)

    def test_a_role_that_cannot_log_in_is_still_an_owner(self) -> None:
        self.catalogue["roles"].append(role("group", can_login=False))
        self.add_database("gamma", "group")
        self.assertEqual(self.audit()[0], 0)
        self.add_database("delta", "group")
        code, output = self.audit()
        self.assertEqual(code, 1, output)
        self.assertIn("owns_many: group -> delta, gamma", output)

    def test_only_a_dated_approval_of_the_exact_set_is_an_exception(self) -> None:
        self.add_database("gamma", "alpha_owner")
        self.assertEqual(self.audit([self.exception()])[0], 0)
        self.assertEqual(self.audit([self.exception(databases=["alpha", "beta"])])[0], 1)
        self.assertEqual(self.audit([self.exception(role="beta_owner")])[0], 1)
        for missing in ("approved_by", "decided_on", "reason"):
            with self.subTest(missing):
                self.assertEqual(self.audit([self.exception(**{missing: None})])[0], 2)
        self.assertEqual(self.audit([self.exception(decided_on="soon")])[0], 2)
        # A third database is outside the approved set, so the exception stops applying.
        self.add_database("delta", "alpha_owner")
        self.assertEqual(self.audit([self.exception()])[0], 1)

    def test_a_catalogue_that_cannot_be_judged_is_never_a_pass(self) -> None:
        good = copy.deepcopy(self.catalogue)
        unknown_flag = {**good["roles"][0], "superuser": None}
        broken: list[dict[str, Any]] = [
            {},
            {**good, "schema": "other"},
            {**good, "databases": []},
            {**good, "roles": []},
            {**good, "roles": good["roles"][1:]},
            {**good, "roles": [unknown_flag, *good["roles"][1:]]},
        ]
        for number, catalogue in enumerate(broken):
            with self.subTest(case=number):
                self.catalogue = catalogue
                self.assertEqual(self.audit()[0], 2)
        self.assertEqual(run(str(LOGIN_AUDIT), "--catalogue", "/nonexistent.json")[0], 2)


class LoginReachesOneDatabase(LoginAudit):
    """@verify=SHACC.5"""

    def test_a_second_login_on_the_same_database_passes(self) -> None:
        code, output = self.audit()
        self.assertEqual(code, 0, output)

    def test_a_login_that_can_connect_to_a_second_database_is_named(self) -> None:
        self.catalogue["roles"][1]["connects"].append("beta")
        code, output = self.audit()
        self.assertEqual(code, 1, output)
        self.assertIn("FINDING reaches_many: alpha_serve -> alpha, beta", output)
        self.assertNotIn("alpha_owner ->", output)

    def test_a_connect_right_of_a_role_that_cannot_log_in_is_not_a_login(self) -> None:
        self.catalogue["roles"].append(role("group", "alpha", "beta", can_login=False))
        self.assertEqual(self.audit()[0], 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
