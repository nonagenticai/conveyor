#!/usr/bin/env python3
"""The rework register is produced for its own snapshot, and nothing passes without it.

@verify=RWR.1 the reader returns the snapshot's own register and the project checks judge it
@verify=RWR.2 a missing, unreadable, empty or foreign register fails every check that needs it
@verify=RWR.3 the producer derives a valid register from a snapshot, and a closed gap leaves it
@verify=RWR.4 the pack build keeps a valid register and replaces a missing or foreign one
@verify=RWR.5 the producer masks private values and refuses to publish one that is left
@verify=RWR.8 the producer refuses to run when it cannot read exactly the Rust snapshot's masks
@verify=RWR.9 the standards generator refuses another snapshot's register, and a changed one
@verify=RWR.10 a project with no open package passes only when the register names it as covered
@verify=RWR.11 rework-project.py, rework-batch.py and materialise-rework.py stop without a register
@verify=RWR.12 no rule and no register can stop the image build or the release; both show the reason
@verify=RWR.13 no rule and no register can stop a publication; the pack and the bundle show the reason
@verify=RWR.14 "not calculated" is never read as "none open": it closes no project and clears no card
@verify=RWR.18 the publisher ships a bundle's own register and never a second one
@verify=RWR.15 the baseline checks of the archived audit report again, and stop nothing

Offline: a small fixture snapshot and fixed ledgers, so that a finding or an expired waiver in the
repository's own ledgers turns no pull request red; no design pack, database or network.
Run: python3 -I scripts/ci/tests/test_rework_register.py
"""

from __future__ import annotations

import contextlib
import copy
import hashlib
import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import types
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
SCRIPTS = ROOT / "scripts"
sys.path.insert(0, str(SCRIPTS))

SNAPSHOT = {"git_sha": "a" * 40, "generated_at": "2026-12-30T09:00:00+00:00"}
CHECKS = ("check_product_findings", "check_artefact_standard", "check_rework_resolution")


def load(name: str, path: Path) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


READER = load("rework_register", SCRIPTS / "rework_register.py")
VERIFIER = load("verify_project_rwr", SCRIPTS / "verify-project.py")


def package(key: str, owner: str, severity: str = "P0") -> dict:
    return {
        "key": key, "owner_project": owner, "severity": severity, "status": "open",
        "standard": "TOGAF", "kind": "RECORD", "mandatory": True, "rule": "mandatory_artefacts",
        "title": key,
    }


def register(**changes) -> dict:
    packages = [package("mandatory_artefacts:RED", "RED")]
    document = {
        "schema": "conveyor-rework/v1", **SNAPSHOT,
        "covers": {"projects": ["GREEN", "RED"], "excluded": []},
        "packages": packages, "summary": {"packages": len(packages), "open": len(packages)},
    }
    document.update(changes)
    document.setdefault("audit", {"ran": True, "found": len(document["packages"])})
    return sealed(document) if "derivation" not in changes else document


def sealed(document: dict, inputs: object = None) -> dict:
    document["derivation"] = {"inputs": inputs}
    if hasattr(READER, "content_digest"):
        document["derivation"]["content"] = READER.content_digest(document)
    return document


# Another snapshot's register, from before RED's gap opened: believing it clears RED.
OLDER = [package("mandatory_artefacts:GREEN", "GREEN")]
BROKEN = {
    "missing": (None, "no register at"),
    "unreadable": ("{", "is unreadable"),
    "an empty file": ("", "is empty"),
    "no package": (
        register(packages=[], summary={"packages": 0, "open": 0}, audit=None), "is empty"
    ),
    "no audit marker": (register(audit=None), "does not say that the audit ran"),
    "a wrong audit count": (
        register(audit={"ran": True, "found": 0}), "the audit found 0, the register lists 1"
    ),
    # The three shapes of the ARCH-DATA report: each made all project checks pass.
    "an empty object": ({}, "schema is"),
    "only an empty package list": ({"packages": []}, "schema is"),
    "a null package list": ({"packages": None}, "schema is"),
    "another commit": (register(git_sha="b" * 40, packages=OLDER), "another snapshot"),
    "another time": (
        register(generated_at="2026-12-29T09:00:00+00:00", packages=OLDER), "another snapshot"
    ),
    "another schema": (register(schema="conveyor-rework/v0"), "schema is"),
    "a wrong count": (register(summary={"packages": 5}), "the summary counts 5"),
    "a repeated key": (
        register(
            packages=[package("k", "RED"), package("k", "RED")], summary={"packages": 2}
        ),
        "repeats a package key",
    ),
    # The right identity and a matching count, but not what was derived.
    "a dropped package": ({**register(packages=[package("k", "RED"), *OLDER],
                                      summary={"packages": 2}),
                           "packages": OLDER, "summary": {"packages": 1},
                           "audit": {"ran": True, "found": 1}}, "content digest"),
    "a package with only a key": (
        {**register(), "packages": [{"key": "mandatory_artefacts:RED"}]}, "content digest"
    ),
    "every status cleared": (
        {**register(), "packages": [{**package("mandatory_artefacts:RED", "RED"),
                                     "status": "cleared"}]},
        "content digest",
    ),
    "no proof of its content": (
        {name: value for name, value in register().items() if name != "derivation"},
        "no content digest",
    ),
    "no package list": (
        {name: value for name, value in register().items() if name != "packages"},
        "has no package list",
    ),
    "no covered projects": (register(covers=None), "does not say which projects it covers"),
    # What a build writes when the rules could not run. For a closure it is no register.
    "not calculated": (
        {"schema": "conveyor-rework/v1", **SNAPSHOT, "state": "not_calculated",
         "reason": "a waiver expired", "audit": {"ran": False}},
        "not calculated: a waiver expired",
    ),
    # A package list does not make it one.
    "not calculated with an empty list": (
        {**register(packages=[], summary={"packages": 0}), "state": "not_calculated",
         "reason": "a waiver expired"},
        "not calculated",
    ),
    # GREEN has no package here: without its name that is "not judged", never "0 open".
    "a project left out": (
        register(covers={"projects": ["RED"]}), "does not cover 1 project"
    ),
}


FINDING = {
    "id": "report-only-fixture", "standard": "MSP", "spec": "§8.3", "severity": "P1",
    "title": "fixture", "problem": "fixture", "evidence": [{"source": "fixture"}],
    "acceptance": "python3 fixture.py", "owner_project": "RED",
}
WAIVER = {
    "accepted_by": "fixture", "accepted_at": "2020-01-01", "decision_ref": "fixture",
    "expires": "2020-01-02", "reason": "fixture",
}
# The ledgers the rules read, by their place in the repository.
LEDGERS = {
    "docs/evidence/v1-conformance-findings.json": {"findings": [{**FINDING, "id": "fixed-fixture"}]},
    "docs/evidence/conformance-baseline.json": {"entries": []},
    "docs/evidence/rework-apply.json": {},
    **{f"docs/evidence/record-{wave}/deep-review-findings.json": {"findings": []}
       for wave in ("w3", "w4", "w5")},
}


def fix_ledgers(root: Path) -> None:
    for name, document in LEDGERS.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text(json.dumps(document), encoding="utf-8")


class Fixture(unittest.TestCase):
    def setUp(self) -> None:
        holder = tempfile.TemporaryDirectory(prefix="rwr-")
        self.addCleanup(holder.cleanup)
        self.base = Path(holder.name)
        self.data = self.base / "data"
        self.data.mkdir()
        (self.base / "docs").mkdir()
        (self.base / "docs" / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};')
        self.ledger = self.base / "ledger.json"
        for name, document in {
            "manifest": {"schema": "design-snapshot/v1", "tenant": "fixture", **SNAPSHOT},
            "programme": {
                "programme": [{"id": "p-id", "key": "P", "name": "Fixture"}],
                "projects": [
                    {"id": "red-id", "key": "RED", "name": "Red", "status": "active", "meta": {}},
                    {"id": "green-id", "key": "GREEN", "name": "Green", "status": "active",
                     "meta": {}},
                ]
            },
            "msp": {"tranches": []}, "architecture": {}, "work": {},
            "secrets": {}, "organisation": {
                name: [] for name in ("industries", "departments", "jobs", "releases", "bindings")
            },
            "artefacts": {"governed_assets": [], "documents": []},
        }.items():
            self.write(self.data / f"{name}.json", document)
        patch = mock.patch.object(READER, "LEDGER", self.ledger, create=True)
        patch.start()
        self.addCleanup(patch.stop)

    @staticmethod
    def write(path: Path, document: object) -> None:
        path.write_text(
            document if isinstance(document, str) else json.dumps(document), encoding="utf-8"
        )

    def judge(self, check: str, project: str) -> tuple[bool, str]:
        """One project check of the real verifier over this snapshot, with a cold cache."""
        VERIFIER._REWORK_CACHE = VERIFIER._REWORK_ERROR = None
        return getattr(VERIFIER, check)(VERIFIER.Snapshot(self.data), project, {})


class Reader(Fixture):
    def test_rwr1_the_checks_judge_the_snapshots_own_register(self) -> None:
        self.write(self.data / "rework.json", register())
        self.assertEqual(READER.build(self.data), register())
        for check in CHECKS:
            passed, detail = self.judge(check, "RED")
            self.assertFalse(passed, check)
            self.assertIn("mandatory_artefacts:RED", detail)
            passed, detail = self.judge(check, "GREEN")
            self.assertTrue(passed, f"{check}: {detail}")

    def test_rwr10_an_audit_that_ran_and_found_nothing_passes(self) -> None:
        clean = register(packages=[], summary={"packages": 0, "open": 0})
        self.assertEqual(clean["audit"], {"ran": True, "found": 0})
        self.write(self.data / "rework.json", clean)
        self.assertEqual(READER.build(self.data), clean)
        for check in CHECKS:
            for project in ("RED", "GREEN"):
                passed, detail = self.judge(check, project)
                self.assertTrue(passed, f"{check}: {detail}")

    def test_rwr1_the_ledger_copy_of_this_snapshot_is_read(self) -> None:
        self.write(self.ledger, register())
        self.assertEqual(READER.build(self.data), register())

    def test_rwr1_an_empty_register_would_pass_every_check(self) -> None:
        """Why the reader must refuse: the checks cannot tell "none open" from "none read"."""
        empty = BROKEN["no package"][0]
        with mock.patch.object(VERIFIER, "build_rework_register", lambda *_: empty):
            for check in CHECKS:
                self.assertTrue(self.judge(check, "RED")[0], check)

    def refused(self, needle: str) -> None:
        with self.assertRaisesRegex(READER.RegisterError, needle) as caught:
            READER.build(self.data)
        self.assertIn("scripts/derive_rework_register.py", str(caught.exception))
        for check in CHECKS:
            for project in ("RED", "GREEN"):
                passed, detail = self.judge(check, project)
                self.assertFalse(passed, f"{check} {project} passed without a register")
                self.assertIn(needle, detail)

    def test_rwr2_a_broken_register_is_never_replaced_by_the_ledger(self) -> None:
        self.write(self.data / "rework.json", BROKEN["no package"][0])
        self.write(self.ledger, register())
        self.refused("is empty")

    def listed(self, document: dict, sha256: str | None = None) -> None:
        self.write(self.data / "rework.json", document)
        raw = (self.data / "rework.json").read_bytes()
        entry = {"path": "rework.json", "bytes": len(raw),
                 "sha256": sha256 or hashlib.sha256(raw).hexdigest()}
        self.write(self.data / "manifest.json", {**SNAPSHOT, "files": [entry]})

    def test_rwr1_a_project_without_open_packages_passes_when_it_is_covered(self) -> None:
        self.listed(register())
        self.assertIn("GREEN", READER.build(self.data)["covers"]["projects"])
        for check in CHECKS:
            passed, detail = self.judge(check, "GREEN")
            self.assertTrue(passed, f"{check}: {detail}")

    def test_rwr2_an_older_register_that_its_manifest_lists_is_refused(self) -> None:
        """The bundle's bytes are proved, but it names no covered project."""
        self.listed({
            name: value for name, value in register().items()
            if name not in ("covers", "derivation")
        })
        self.refused("does not say which projects it covers")

    def test_rwr2_a_wrong_manifest_digest_is_refused(self) -> None:
        self.listed(register(), sha256="0" * 64)
        self.refused("its sha256 differs")

    def test_rwr2_a_snapshot_without_an_identity_is_refused(self) -> None:
        self.write(self.data / "rework.json", register())
        self.write(self.data / "manifest.json", {"schema": "design-snapshot/v1"})
        self.refused("names no git_sha and generated_at")


def broken_test(place: str, document: object, needle: str):
    def test(self: Reader) -> None:
        if document is not None:
            self.write(self.data / "rework.json" if place == "snapshot" else self.ledger, document)
        self.refused(needle)

    return test


for label, (document, needle) in BROKEN.items():
    for place in ("snapshot", "ledger"):
        if document is None and place == "ledger":
            continue
        setattr(
            Reader,
            f"test_rwr2_{label.replace(' ', '_')}_in_the_{place}",
            broken_test(place, document, needle),
        )


class Producer(Fixture):
    def setUp(self) -> None:
        super().setUp()
        self.producer = load("derive_rework_register", SCRIPTS / "derive_rework_register.py")
        self.named = {
            path.resolve() for pattern in self.producer.REPOSITORY_INPUTS
            for path in ROOT.glob(pattern)
        }
        ledgers = self.base / "ledgers"
        fix_ledgers(ledgers)
        for patch in (
            mock.patch.multiple(
                self.producer, **{name: self.fixed(ledgers, getattr(self.producer, name))
                                  for name in ("V1_FINDINGS", "BASELINE", "DEEP_REVIEWS")}),
            mock.patch.object(self.producer.rules, "_load_rework_receipt", lambda: ({}, set())),
        ):
            patch.start()
            self.addCleanup(patch.stop)

    @staticmethod
    def fixed(ledgers: Path, real: Path | tuple[Path, ...]) -> Path | tuple[Path, ...]:
        if isinstance(real, tuple):
            return tuple(Producer.fixed(ledgers, path) for path in real)
        return ledgers / real.relative_to(ROOT)

    def test_rwr3_a_register_is_derived_and_a_closed_gap_leaves_it(self) -> None:
        derived, report, known = self.producer.derive(self.data)
        self.write(self.data / "rework.json", derived)
        self.assertEqual(READER.build(self.data), derived)
        self.assertEqual({name: derived[name] for name in SNAPSHOT}, SNAPSHOT)
        self.assertEqual(derived["audit"], {"ran": True, "found": len(derived["packages"])})
        self.assertEqual(derived["covers"], {"projects": ["GREEN", "RED"], "excluded": []})
        keys = {row["key"] for row in derived["packages"]}
        self.assertLessEqual(keys, known)
        # The fixture carries no registry: that is reported, never read as zero open PRs.
        # The baseline checks travel with the gaps (RWR.15); the fixed baseline has no header.
        self.assertTrue(
            any("header is missing" in text for text in report["baseline"]["findings"]), report)
        unmeasured = {gap["rule"] for gap in report["gaps"] if gap["disposition"] == "unprovable"}
        self.assertLessEqual(
            {"unsequenced_pr", "duplicate_work_package_pr", "task_pr_forbidden",
             "work_package_pr_missing"},
            unmeasured,
        )
        # With a registry the rule is measured: one task issue that owns a pull request is one
        # open package, and the package leaves the register when that pull request is gone.
        self.assertEqual(self.task_packages([{"number": 9204, "state": "OPEN"}]), 1)
        self.assertEqual(self.task_packages([]), 0)

    def task_packages(self, pulls: list[dict]) -> int:
        programme = json.loads((self.data / "programme.json").read_text())
        wp = "wp:33333333-3333-4333-8333-333333333333"
        programme["issue_registry"] = {
            "issues": [
                {"number": 9104, "state": "OPEN", "prs": pulls,
                 "labels": [{"name": "task"}, {"name": wp}]}
            ]
        }
        self.write(self.data / "programme.json", programme)
        derived, _, _ = self.producer.derive(self.data)
        return sum(row["rule"] == "task_pr_forbidden" for row in derived["packages"])

    def test_rwr3_check_reports_open_cleared_and_unknown_keys(self) -> None:
        result = (register(), {}, {"mandatory_artefacts:RED", "wsjf_inputs:RED"})
        with mock.patch.object(self.producer, "derive", return_value=result):
            for key, code in (
                ("mandatory_artefacts:RED", 1), ("wsjf_inputs:RED", 0), ("no_such_rule:RED", 1)
            ):
                self.assertEqual(self.producer.main(["--check", key]), code, key)

    INPUTS = {"repository": "r1", "snapshot": "s1"}

    def ensure(self, step: str = "ensure") -> tuple[str, mock.Mock]:
        fresh = sealed(
            register(packages=[package("fresh", "RED")], summary={"packages": 1}), self.INPUTS
        )
        report = {"gaps": [], "snapshot": SNAPSHOT}
        derive = mock.Mock(return_value=(copy.deepcopy(fresh), report, set()))
        with mock.patch.multiple(
            self.producer, PACK=self.data, LEDGER=self.ledger,
            GAP_REPORT=self.base / "gaps.json", derive=derive,
            input_digests=lambda *_: self.INPUTS,
        ):
            return getattr(self.producer, step)(), derive

    def installed(self) -> str:
        pack = json.loads((self.data / "rework.json").read_text())
        self.assertEqual(pack, json.loads(self.ledger.read_text()), "the ledger is not its copy")
        self.assertEqual(READER.build(self.data), pack)
        return pack["packages"][0]["key"]

    def test_rwr4_a_valid_register_is_kept(self) -> None:
        self.write(self.data / "rework.json", sealed(register(), self.INPUTS))
        self.write(self.base / "gaps.json", {"gaps": [], "snapshot": SNAPSHOT})
        for _ in range(2):
            outcome, derive = self.ensure()
            self.assertTrue(outcome.startswith("kept"), outcome)
            derive.assert_not_called()
            self.assertEqual(self.installed(), "mandatory_artefacts:RED")

    def test_rwr4_a_kept_register_has_its_own_gap_report(self) -> None:
        for label, report in (
            ("missing", None),
            ("not calculated", {"state": "not_calculated", "reason": "x", "snapshot": SNAPSHOT}),
            ("foreign", {"gaps": [], "snapshot": {**SNAPSHOT, "git_sha": "b" * 40}}),
        ):
            with self.subTest(label):
                self.write(self.data / "rework.json", sealed(register(), self.INPUTS))
                (self.base / "gaps.json").unlink(missing_ok=True)
                if report:
                    self.write(self.base / "gaps.json", report)
                self.assertTrue(self.ensure()[0].startswith("derived"))
                written = json.loads((self.base / "gaps.json").read_text())
                self.assertEqual(written, {"gaps": [], "snapshot": SNAPSHOT})
                self.assertTrue(self.ensure()[0].startswith("kept"))

    def test_rwr4_changed_inputs_replace_a_register_that_is_whole(self) -> None:
        for label, inputs in (
            ("changed rules or seed", {**self.INPUTS, "repository": "r0"}),
            ("changed rows", {**self.INPUTS, "snapshot": "s0"}),
            ("no inputs recorded", None),
        ):
            with self.subTest(label):
                self.write(self.data / "rework.json", sealed(register(), inputs))
                outcome, _ = self.ensure()
                self.assertTrue(outcome.startswith("derived"), outcome)
                self.assertEqual(self.installed(), "fresh")
                self.assertTrue(self.ensure()[0].startswith("kept"))

    def test_rwr18_the_publisher_keeps_the_register_of_a_bundle(self) -> None:
        """Other rules, another seed or other carried rows change nothing that was checked."""
        gaps = {"gaps": [], "snapshot": SNAPSHOT}
        for label, inputs in (("other inputs", {"repository": "r0", "snapshot": "s0"}),
                              ("no inputs recorded", None)):
            for report in (gaps, None):
                with self.subTest(f"{label}, gap report {report}"):
                    self.write(self.data / "rework.json", sealed(register(), inputs))
                    (self.base / "gaps.json").unlink(missing_ok=True)
                    if report:
                        self.write(self.base / "gaps.json", report)
                    before = (self.data / "rework.json").read_bytes()
                    self.assertTrue(self.ensure("keep_installed")[0].startswith("kept with its bundle"))
                    self.assertEqual((self.data / "rework.json").read_bytes(), before)
                    self.assertEqual(self.installed(), "mandatory_artefacts:RED")
                    self.assertEqual(json.loads((self.base / "gaps.json").read_text()), gaps)

    def test_rwr18_the_publisher_keeps_a_register_that_is_not_calculated(self) -> None:
        kept = READER.not_calculated(self.data, "a rule failed")
        self.write(self.data / "rework.json", kept)
        self.assertTrue(self.ensure("keep_installed")[0].startswith("kept with its bundle"))
        self.assertEqual(json.loads((self.data / "rework.json").read_text()), kept)
        self.assertEqual(json.loads((self.base / "gaps.json").read_text())["state"], "not_calculated")

    def test_rwr18_the_publisher_refuses_a_bundle_without_its_own_register(self) -> None:
        for label, (document, _) in BROKEN.items():
            if label == "not calculated":
                continue
            with self.subTest(label):
                path = self.data / "rework.json"
                path.unlink(missing_ok=True)
                self.ledger.unlink(missing_ok=True)
                if document is not None:
                    self.write(path, document)
                before = path.read_bytes() if document is not None else None
                with self.assertRaises(READER.RegisterError):
                    self.ensure("keep_installed")
                self.assertFalse(self.ledger.exists(), "a ledger was written")
                self.assertEqual(path.read_bytes() if path.exists() else None, before)

    def test_rwr4_a_listed_register_is_replaced_with_its_manifest_entry(self) -> None:
        entry = {"path": "rework.json", "bytes": 1, "sha256": "0" * 64}
        self.write(self.data / "manifest.json", {**SNAPSHOT, "files": [entry]})
        self.write(self.data / "rework.json", register())
        self.ensure()
        self.assertEqual(self.installed(), "fresh")

    def test_rwr4_the_input_digest_follows_rows_and_not_build_outputs(self) -> None:
        def digests() -> dict:
            return self.producer.input_digests(self.data, self.base / "docs")

        first = digests()
        for name in ("rework.json", "standards.json", "standards.js"):
            self.write(self.data / name, {"written": "by the build"})
        self.assertEqual(digests(), first)
        self.write(self.data / "work.json", {"cards": []})
        self.assertEqual(digests()["repository"], first["repository"])
        self.assertNotEqual(digests()["snapshot"], first["snapshot"])

    def test_rwr4_every_repository_file_the_rules_open_is_an_input(self) -> None:
        opened: set[str] = set()
        active = True

        def record(event: str, args: tuple) -> None:
            if active and event == "open" and isinstance(args[0], (str, Path)):
                opened.add(os.path.realpath(args[0]))

        sys.addaudithook(record)
        self.producer.derive(self.data)
        active = False
        root = self.producer.ROOT.resolve()
        named = {str(path) for path in self.named}
        repository = {
            path for path in opened
            if path.startswith(f"{root}/") and "__pycache__" not in path and Path(path).is_file()
            # The tracked action registry is hashed with the snapshot's rows.
            and not path.startswith(f"{root}/docs/design/data/")
        }
        self.assertIn(str(root / "governance/conformance.json"), repository)
        self.assertEqual(repository - named, set())
        # The fixtures stand in for these, so the recording above cannot see them.
        self.assertLessEqual({(ROOT / name).resolve() for name in LEDGERS}, self.named)

    def test_rwr4_every_broken_register_is_replaced(self) -> None:
        for label, (document, _) in BROKEN.items():
            with self.subTest(label):
                (self.data / "rework.json").unlink(missing_ok=True)
                self.ledger.unlink(missing_ok=True)
                if document is not None:
                    self.write(self.data / "rework.json", document)
                outcome, derive = self.ensure()
                self.assertTrue(outcome.startswith("derived"), outcome)
                derive.assert_called_once()
                self.assertEqual(self.installed(), "fresh")

    def test_rwr5_private_values_are_masked(self) -> None:
        host = "db.inter" + "nal"
        mail = "someone" + "@example.org"
        text = self.producer.published({"note": f"{host} {mail} /Users/" + "someone/x"})
        for value in (host, mail, "/Users/" + "someone"):
            self.assertNotIn(value, text)

    def test_rwr5_every_rust_mask_is_applied(self) -> None:
        patterns = self.producer.snapshot_patterns()
        self.assertEqual(len(patterns), 13)
        for text, masked in (
            ("host.inter" + "nal", "host.example.com"), ("h" + "p1", "compute-1"),
            ("stra" + "to-server", "deploy-host"), ("10.1" + ".2.3", "[redacted-ip]"),
        ):
            self.assertEqual(self.producer.mask(text, patterns), masked)

    def test_rwr8_a_mask_that_cannot_be_read_exactly_stops_the_producer(self) -> None:
        source = self.producer.SNAPSHOT_SOURCE.read_text(encoding="utf-8")
        email = 'regex::Regex::new(r"[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}")'
        phone = email.replace(email[20:-2], "[+]31[0-9]{9}")
        static = "static PHONE_PATTERN: std::sync::LazyLock<regex::Regex> = " \
            "std::sync::LazyLock::new(|| {\n    " + phone + '.expect("x")\n});\n'
        step = '    let masked = TAILNET_PATTERN.replace_all(&masked, "tailnet");\n'
        new_step = '    let masked = PHONE_PATTERN.replace_all(&masked, "[phone]");\n'
        bearer = '    let masked = BEARER_PATTERN.replace_all(&masked, "Bearer [redacted-token]");\n'
        mail_step = '    let masked = EMAIL_PATTERN.replace_all(&masked, "***@redacted");\n'
        changes = {
            # The two a review measured: EMAIL read TOKEN's text and IP read HOME_PATH's.
            "a named constant": (email, "regex::Regex::new(EMAIL_SOURCE)", "EMAIL_PATTERN is not"),
            "a builder": (
                'regex::Regex::new(r"\\b(?:\\d{1,3}\\.)', 'regex::RegexBuilder::new(r"\\b(?:\\d{1,3}\\.)',
                "IP_PATTERN is not",
            ),
            "a joined string": (email, email[:-1] + '.to_owned() + "x")', "EMAIL_PATTERN is not"),
            "a plain string": ('Regex::new(r"nonagenticai/git', 'Regex::new("nonagenticai/git',
                               "PRIVATE_REPO_PATTERN is not"),
            "a Rust-only class": ("[A-Z ]*PRIVATE", "[[:upper:] ]*PRIVATE", "PRIVATE_KEY_PATTERN"),
            "a new pattern": ("/// Mask one free-text", static + "/// Mask one free-text", "PHONE"),
            "a new pattern in use": (step, step + new_step, "PHONE"),
            "a renamed pattern": ("static EMAIL_PATTERN", "static MAIL_PATTERN", "'MAIL'"),
            "a dropped step": (step, "", "redact_string applies"),
            "another order": (bearer + mail_step, mail_step + bearer, "redact_string applies"),
            "another replacement": ('(&masked, "***@redacted")', '(&masked, "[mail]")', "redact_string applies"),
            "another node name": ('"gpu-1"', '"gpu-2"', "redact_string applies"),
            "an unreadable step": (step, step + "    let masked = masked.replace('a', \"b\");\n",
                                   "cannot be read"),
        }
        variant = self.base / "snapshot.rs"
        with mock.patch.object(self.producer, "SNAPSHOT_SOURCE", variant):
            variant.write_text(source, encoding="utf-8")
            self.producer.snapshot_patterns()
            for label, (old, new, needle) in changes.items():
                with self.subTest(label):
                    self.assertEqual(source.count(old), 1, "the control no longer matches")
                    variant.write_text(source.replace(old, new), encoding="utf-8")
                    with self.assertRaisesRegex(READER.RegisterError, needle):
                        self.producer.snapshot_patterns()

    def test_rwr14_a_long_reason_is_masked_before_it_is_cut(self) -> None:
        secret = "fixture" + "word"
        for size in range(330, 420, 3):
            url = f"postgres://svc:{secret}@db.example/x "
            failed = subprocess.CompletedProcess([], 1, stdout="", stderr=url + "e" * size)
            with mock.patch.object(self.producer.subprocess, "run", return_value=failed):
                with self.assertRaises(READER.RegisterError) as caught:
                    self.producer.standards_findings(self.data, self.base, None, self.base / "f")
            reason = self.producer.public_reason(caught.exception)
            self.assertNotIn(secret, reason)
            self.assertLessEqual(len(reason), 400)
            self.assertIn("standards findings failed (exit 1)", reason)

    def test_rwr14_a_credential_in_an_error_is_masked(self) -> None:
        secret = "fixture" + "word123"
        for text in (f"password={secret}", f"api_key: {secret}", f"'token': '{secret}'",
                     f"sk-{secret}", f"Password = \"{secret}\""):
            self.assertNotIn(secret, self.producer.public_reason(ValueError(f"no {text} x")), text)

    def test_rwr14_settle_replaces_what_a_stopped_producer_left(self) -> None:
        path, script = self.data / "rework.json", self.data / "snapshot.js"
        for reason, state in (("", None), ("the producer stopped (exit 137)", "not_calculated")):
            self.write(path, register())
            self.write(script, READER.SNAPSHOT_JS + json.dumps({"rework": register()}) + ";\n")
            with contextlib.redirect_stderr(io.StringIO()):
                settled = READER.settle(self.data, path, None, reason)
            self.assertEqual(settled.get("state"), state)
            self.assertEqual(json.loads(path.read_text()), settled)
            # The console reads the register from here.
            embedded = script.read_text()[len(READER.SNAPSHOT_JS):].rstrip(";\n")
            self.assertEqual(json.loads(embedded)["rework"], settled)

    def test_rwr14_settle_quotes_nothing_from_an_unusable_file(self) -> None:
        mail = "someone" + "@example.org"
        for document in (register(schema=mail), "{" + mail, register(git_sha=mail)):
            self.write(self.data / "rework.json", document)
            errors = io.StringIO()
            with contextlib.redirect_stderr(errors):
                settled = READER.settle(self.data, self.data / "rework.json", None, "")
            self.assertEqual(settled["state"], "not_calculated")
            self.assertNotIn(mail, json.dumps(settled) + errors.getvalue())

    def test_rwr5_a_value_the_mask_misses_stops_the_publish(self) -> None:
        with mock.patch.object(self.producer, "mask", lambda value, _: value):
            with self.assertRaisesRegex(READER.RegisterError, "private values are left"):
                self.producer.published({"note": "someone" + "@example.org"})


class Factories(Fixture):
    """The two scripts that write to the record or its receipts from the register."""

    def discharge(self) -> list[str]:
        """The cards the project factory clears over this snapshot."""
        factory = load("rework_project_rwr", SCRIPTS / "rework-project.py")
        cleared: list[str] = []
        runner = object.__new__(factory.Runner)
        runner.project, runner.dry_run = "RED", False
        runner.owned_rework_cards = lambda: [
            {"card": key, "key": key, "active": "a", "done": "d"}
            for key in ("mandatory_artefacts:RED", "wsjf_inputs:RED")
        ]
        runner.snapshot_now = lambda _: str(self.data)
        runner.discharge_card = lambda card, *_: cleared.append(card)
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                runner.discharge_rework_cards()
        except SystemExit:
            self.stopped = True
        return cleared

    def test_rwr11_the_project_factory_clears_only_what_a_whole_register_closed(self) -> None:
        self.write(self.data / "rework.json", register())
        self.assertEqual(self.discharge(), ["wsjf_inputs:RED"])

    def test_rwr11_the_project_factory_clears_no_card_without_a_register(self) -> None:
        for label, (document, _) in BROKEN.items():
            with self.subTest(label):
                self.stopped = False
                (self.data / "rework.json").unlink(missing_ok=True)
                if document is not None:
                    self.write(self.data / "rework.json", document)
                self.assertEqual(self.discharge(), [])
                self.assertTrue(self.stopped, "the factory went on")

    def test_rwr11_the_project_factory_never_clears_every_card_at_once(self) -> None:
        """Also when the audit truly found 0: the control is one open package of another project."""
        self.stopped = False
        self.write(self.data / "rework.json", register(
            packages=[], summary={"packages": 0, "open": 0}))
        self.assertEqual(self.discharge(), [])
        self.assertTrue(self.stopped)
        self.write(self.data / "rework.json", register(packages=OLDER))
        self.assertEqual(self.discharge(), ["mandatory_artefacts:RED", "wsjf_inputs:RED"])

    def test_rwr11_no_card_is_reported_cleared_without_a_register(self) -> None:
        cards = load("materialise_rework_rwr", SCRIPTS / "materialise-rework.py")
        path = self.data / "rework.json"
        for label, (document, needle) in {"valid": (register(), ""), **BROKEN}.items():
            with self.subTest(label):
                path.unlink(missing_ok=True)
                if document is not None:
                    self.write(path, document)
                errors = io.StringIO()
                with contextlib.redirect_stderr(errors), \
                        contextlib.redirect_stdout(io.StringIO()), \
                        mock.patch.object(cards, "Snapshot", mock.Mock()), \
                        mock.patch.object(cards, "select", return_value=[]) as select:
                    code = cards.main([
                        "--register", str(path), "--data", str(self.data),
                        "--receipt", str(self.base / "receipt.json"),
                    ])
                self.assertEqual((code, select.called), (0, True) if label == "valid" else (2, False))
                if document is not None:
                    self.assertIn(needle, errors.getvalue())

    def test_rwr11_the_batch_hands_out_no_snapshot_without_a_register(self) -> None:
        batch = load("rework_batch_rwr", SCRIPTS / "rework-batch.py")
        done = types.SimpleNamespace(returncode=0, stdout="", stderr="")
        for name, error in (("a", None), ("b", READER.RegisterError("no register"))):
            (self.base / name).mkdir()
            with self.subTest(str(error)), \
                    mock.patch.object(batch.tempfile, "mkdtemp", return_value=self.base / name), \
                    mock.patch.object(batch, "publish_beside", side_effect=error), \
                    mock.patch.object(batch, "RegisterError", READER.RegisterError), \
                    mock.patch.object(batch.subprocess, "run", return_value=done), \
                    mock.patch.dict(os.environ, {
                        "PROGRAMME_RECORD_BIN": sys.executable, "SNAPSHOT_DATABASE_URL": "fixture"}):
                path, reason = batch.fresh_snapshot("a" * 40, "fixture")
                self.assertEqual(path is None, error is not None, reason)
                if error:
                    self.assertIn("rework register failed: no register", reason)


class Standards(Fixture):
    """`generate-standards.py` names packages in the published record."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.generator = load("generate_standards_rwr", SCRIPTS / "generate-standards.py")

    def place(self, name: str, document: dict) -> None:
        text = json.dumps(document)
        self.write(
            self.data / name,
            text if name.endswith("json") else f"window.CONVEYOR_REWORK = {text};\n",
        )

    def test_rwr9_the_snapshots_own_register_is_read(self) -> None:
        self.assertIsNone(self.generator.load_register(self.data))
        self.place("rework.js", register())
        self.assertEqual(self.generator.load_register(self.data), register())
        (self.data / "rework.js").unlink()
        self.place("rework.json", register())
        self.assertEqual(self.generator.load_register(self.data), register())

    def test_rwr9_a_foreign_or_changed_register_is_refused(self) -> None:
        output = self.base / "out"
        for name in ("rework.json", "rework.js"):
            for label, (document, needle) in BROKEN.items():
                # The generator belongs to the build: it shows "not calculated" (RWR.12).
                if not isinstance(document, dict) or label == "not calculated":
                    continue
                with self.subTest(f"{label} in {name}"):
                    self.place(name, document)
                    with self.assertRaisesRegex(READER.RegisterError, needle):
                        self.generator.load_register(self.data)
                    if name == "rework.js":
                        continue
                    # The same file named with --register, as both publish scripts do.
                    errors = io.StringIO()
                    command = [
                        "generate-standards.py", "--snapshot", str(self.data),
                        "--outputs-dir", str(self.base / "docs"), "--data-out", str(output),
                        "--register", str(self.data / name),
                    ]
                    with mock.patch.object(sys, "argv", command), \
                            contextlib.redirect_stderr(errors), \
                            contextlib.redirect_stdout(io.StringIO()):
                        self.assertEqual(self.generator.main(), 1)
                    self.assertIn(needle, errors.getvalue())
                    self.assertFalse(output.exists(), "a record was written")
            (self.data / name).unlink()


# Every step of the build that is not about the register; the real ones need the whole record.
# `check-pack-publication.py` compares a bundle with the packs on main; `design_pack_data.sh` runs it
# over a bundle that carries a register.
OTHER_STEPS = (
    "scripts/verify-claims.py", "scripts/build-coverage.py", "scripts/build-v2-coverage.py",
    "scripts/ci/check-claims-feed.py", "scripts/model-artefacts.py",
    "scripts/build-programme-plan.py", "scripts/proof/extraction-index.py",
    "scripts/normalize-outputs-provenance.py", "scripts/proof/merge-delivery-corpus.py",
    "scripts/ci/check-pack-publication.py",
)
# `conveyor snapshot`: the rows, the register when it is this snapshot's, and the manifest.
CONVEYOR = '''#!/usr/bin/env python3
import hashlib, json, shutil, sys
from pathlib import Path
rows, args = Path(__file__).parent / "rows", sys.argv[2:]
option = lambda name: args[args.index(name) + 1] if name in args else None
out = Path(option("--out"))
identity = json.loads((rows / "data/manifest.json").read_text())
if option("--conformance") and (rows / "final.json").is_file():
    identity = json.loads((rows / "final.json").read_text())
if "--manifest-only" not in args:
    shutil.copytree(rows / "data", out, dirs_exist_ok=True)
    shutil.copytree(rows / "docs", out.parent / "docs", dirs_exist_ok=True)
    payload = {"schema": "design-snapshot/v1", "generated_at": identity["generated_at"]}
    if option("--conformance"):
        register = json.loads(Path(option("--conformance")).read_text())
        assert register["schema"] == "conveyor-rework/v1"
        if all(register.get(n) == identity[n] for n in ("git_sha", "generated_at")):
            (out / "rework.json").write_text(json.dumps(register))
            payload["rework"] = register
    (out / "snapshot.js").write_text(f"window.CONVEYOR_SNAPSHOT = {json.dumps(payload)};\\n")
def entry(path, name):
    raw = path.read_bytes()
    return {"path": name, "sha256": hashlib.sha256(raw).hexdigest(), "bytes": len(raw), "records": 0}
files = [entry(p, p.relative_to(out).as_posix()) for p in sorted(out.rglob("*"))
         if p.is_file() and p.name != "manifest.json"]
files += [entry(p, "../docs/" + p.relative_to(out.parent / "docs").as_posix())
          for p in sorted((out.parent / "docs").rglob("*")) if p.is_file()]
(out / "manifest.json").write_text(json.dumps({**identity, "files": files}))
'''


def copy_repository(root: Path, inputs: tuple[str, ...]) -> None:
    for pattern in (
        *inputs, "scripts/*.py", "scripts/ci/*.py", "scripts/ci/*.sh", "scripts/templates/*",
        "scripts/ci/tests/test_rework_register.py", "docs/design/scripts/*",
        ".github/workflows/publish-pack.yml",
    ):
        for source in ROOT.glob(pattern):
            target = root / source.relative_to(ROOT)
            if source.is_file() and not target.exists():
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, target)


class ReportOnly(Fixture):
    """The real build and publish scripts over a copy of the repository, with fixed ledgers.

    Only the steps in OTHER_STEPS and the `conveyor` binary are stand-ins.
    """

    @classmethod
    def setUpClass(cls) -> None:
        holder = tempfile.TemporaryDirectory(prefix="rwr-repository-")
        cls.addClassCleanup(holder.cleanup)
        cls.template = Path(holder.name) / "repository"
        inputs = load("derive_rework_register", SCRIPTS / "derive_rework_register.py").REPOSITORY_INPUTS
        copy_repository(cls.template, inputs)
        fix_ledgers(cls.template)
        for name in OTHER_STEPS:
            (cls.template / name).parent.mkdir(parents=True, exist_ok=True)
            (cls.template / name).write_text("")
        (cls.template / "scripts/ci/fetch-design-pack.sh").write_text("")

    def setUp(self) -> None:
        super().setUp()
        self.root = self.base / "repository"
        shutil.copytree(self.template, self.root)
        self.pack = self.root / "docs/design"
        self.stub = self.base / "stub"
        shutil.copytree(self.data, self.stub / "rows/data")
        shutil.copytree(self.base / "docs", self.stub / "rows/docs")
        self.conveyor = self.stub / "conveyor"
        self.conveyor.write_text(CONVEYOR)
        self.conveyor.chmod(0o755)
        self.run_in_root("git", "init", "-q")
        self.run_in_root("git", "-c", "user.name=f", "-c", "user.email=f@f", "-c",
                         "core.hooksPath=/dev/null", "commit", "-q", "--allow-empty", "-m", "fixture")
        self.run_in_root(str(self.conveyor), "snapshot", "--out", str(self.pack / "data"))

    def run_in_root(self, *command: str) -> str:
        environment = {
            name: value for name, value in os.environ.items()
            if name not in ("GITHUB_ACTIONS", "PACK_DATA_REF", "PACK_DATA_PIN", "CONVEYOR_BIN")
        }
        environment.update(
            HOMEPAGE=str(self.base / "homepage"), BUNDLE_DIR=str(self.base / "bundle"), **self.extra
        )
        done = subprocess.run(
            command, cwd=self.root, capture_output=True, text=True, check=False, env=environment
        )
        self.assertEqual(done.returncode, 0, f"{command} stopped\n{done.stdout}\n{done.stderr}")
        return done.stdout + done.stderr

    extra: dict[str, str] = {}

    # ── the four paths, each with the commands its workflow or operator runs ──────────────────
    def build(self) -> tuple[Path, str]:
        """The image build of ci-public.yml and the two image builds of release.yml."""
        return self.pack, self.run_in_root("bash", "scripts/ci/build-design-pack.sh")

    def publication(self) -> tuple[Path, str]:
        """publish-pack.yml: build, copy the register to its ledger, check, then push the ref."""
        output = self.run_in_root("bash", "scripts/ci/design-pack.sh", "--build", "--no-fetch")
        shutil.copy2(self.pack / "data/rework.json", self.root / "docs/evidence/rework-register.json")
        return self.pack, output

    def bundle(self) -> tuple[Path, str]:
        """The operator's database half; the pack build that installs it follows."""
        self.extra = {"CONVEYOR_BIN": str(self.conveyor)}
        output = self.run_in_root("bash", "docs/design/scripts/publish-data.sh", "--data-only")
        return self.base / "bundle/docs/design", output

    def live(self) -> tuple[Path, str]:
        """The operator's whole publish into the pack and the homepage mirror."""
        (self.base / "homepage/design").mkdir(parents=True)
        self.extra = {"CONVEYOR_BIN": str(self.conveyor)}
        output = self.run_in_root("bash", "docs/design/scripts/publish-data.sh")
        return self.pack, output

    # ── what can go wrong ─────────────────────────────────────────────────────────────────────
    def finding(self, **changes: object) -> None:
        path = self.root / "docs/evidence/v1-conformance-findings.json"
        ledger = json.loads(path.read_text())
        ledger["findings"].append({**FINDING, **changes})
        self.write(path, ledger)

    def append(self, name: str, text: str) -> None:
        with (self.root / name).open("a") as handle:
            handle.write(text)

    FAILURES = {
        "a rule failure": (lambda self: self.finding(problem=""), "has no problem"),
        "an expired waiver": (lambda self: self.finding(waiver=WAIVER), "waiver expired at 2020-01-02"),
        "an unforeseen error": (
            lambda self: self.append("scripts/conformance_rules.py",
                                     "\n\ndef build_register(*_):\n    raise KeyError('fixture')\n"),
            "KeyError: 'fixture'",
        ),
        "rules that do not load": (
            lambda self: self.append("scripts/conformance_rules.py", "\nthis is not Python\n"),
            "the producer stopped",
        ),
        "a producer that dies": (
            lambda self: self.write(self.root / "scripts/derive_rework_register.py",
                                    "import os, signal\nos.kill(os.getpid(), signal.SIGKILL)\n"),
            "the producer stopped",
        ),
        "a producer that writes no usable register": (
            lambda self: self.write(self.root / "scripts/derive_rework_register.py", ""),
            "no usable register",
        ),
        "a changed mask": (
            lambda self: self.append("crates/pack/src/snapshot.rs", "\nstatic NEW_PATTERN: u8 = 0;\n"),
            "masks",
        ),
    }

    def install(self, document: object) -> None:
        for target in (self.pack / "data", self.stub / "rows/data"):
            (target / "rework.json").unlink(missing_ok=True)
            if document is not None:
                self.write(target / "rework.json", document)

    def shown(self, pack: Path, output: str, reason: str) -> None:
        """The step went on, and everything it wrote says that the register is not calculated."""
        document = json.loads((pack / "data/rework.json").read_text())
        self.assertEqual(document["state"], "not_calculated")
        self.assertIn(reason, document["reason"])
        self.assertNotIn("packages", document, "a list would read as a count")
        self.assertNotIn("summary", document)
        self.assertEqual({name: document[name] for name in SNAPSHOT}, SNAPSHOT)
        self.assertNotIn(str(self.root), json.dumps(document))
        self.assertIn("NOT CALCULATED", output)
        self.assertIn(reason, output)
        # RWR.14, over the very file that was shipped.
        (self.data / "rework.json").write_bytes((pack / "data/rework.json").read_bytes())
        self.refused_closure()

    def refused_closure(self) -> None:
        for check in CHECKS:
            for project in ("RED", "GREEN"):
                passed, detail = self.judge(check, project)
                self.assertFalse(passed, f"{check} {project}")
                self.assertIn("not calculated", detail)

    def checked(self) -> str:
        """The register's check that publish-pack.yml runs before it pushes the ref."""
        return self.run_in_root("node", "docs/design/scripts/check-data.cjs")

    def shown_in_the_pack(self, pack: Path, reason: str) -> None:
        output = self.checked()
        output += self.run_in_root("node", "docs/design/scripts/check-standards.cjs",
                                   "--data", str(pack / "data"), "--documents", str(pack))
        self.assertEqual(output.count("NOT CALCULATED"), 2, output)
        self.assertNotRegex(output, r"\b0 packages")
        for name in ("index.html", *[row["document"]["path"].rsplit("/", 1)[1] for row in json.loads(
                (pack / "data/standards.json").read_text())["artefacts"][:3]]):
            self.assertIn("not calculated", (pack / "docs/standards" / name).read_text(), name)
        gaps = json.loads((self.root / "docs/evidence/conformance-gap-register.json").read_text())
        self.assertEqual(gaps["state"], "not_calculated")
        self.assertNotIn("gaps", gaps, "an empty list would read as no gap")
        ledger = json.loads((self.root / "docs/evidence/rework-register.json").read_text())
        self.assertEqual(ledger, json.loads((pack / "data/rework.json").read_text()))

    def survives(self, step: str, *labels: str) -> None:
        for label in labels or ("a rule failure", "an expired waiver", "a producer that dies"):
            break_it, reason = self.FAILURES[label]
            for installed, document in (("missing", None), ("foreign", register(git_sha="b" * 40))):
                with self.subTest(f"{label}, {installed} register"):
                    self.setUp()
                    self.install(document)
                    break_it(self)
                    pack, output = getattr(self, step)()
                    self.shown(pack, output, reason)
                    if step != "bundle":
                        self.shown_in_the_pack(pack, reason)

    def test_rwr12_nothing_stops_the_image_build_or_the_release(self) -> None:
        self.survives("build", *self.FAILURES)

    def test_rwr13_nothing_stops_the_pack_publication(self) -> None:
        self.survives("publication")

    def test_rwr18_the_publisher_builds_with_the_register_of_the_bundle(self) -> None:
        """The workflow's command, over other rules than the ones the register came from."""
        workflow = (ROOT / ".github/workflows/publish-pack.yml").read_text()
        build = workflow.index("design-pack.sh --build")
        self.assertIn('PACK_KEEP_REGISTER: "1"', workflow[:build])
        pack, _ = self.build()
        installed = pack / "data/rework.json"
        before = installed.read_bytes()
        self.finding()
        self.extra = {"PACK_KEEP_REGISTER": "1"}
        self.publication()
        self.assertEqual(installed.read_bytes(), before)
        self.checked()
        self.extra = {}
        self.build()
        self.assertNotEqual(installed.read_bytes(), before, "the control: the rules did change")
        # A bundle without a register of its own stops the job before it can push.
        self.install(register(git_sha="b" * 40))
        done = subprocess.run(
            ["bash", "scripts/ci/design-pack.sh", "--build", "--no-fetch"], cwd=self.root,
            capture_output=True, text=True, check=False,
            env={**os.environ, "PACK_KEEP_REGISTER": "1"},
        )
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("the bundle has no register of its own", done.stdout + done.stderr)

    def test_rwr13_nothing_stops_the_data_bundle(self) -> None:
        self.survives("bundle")

    def test_rwr13_nothing_stops_the_live_publish(self) -> None:
        self.survives("live")

    def test_rwr13_a_final_snapshot_of_another_time_says_so(self) -> None:
        """The snapshot leaves the register out then; the pack must not stay silent about it."""
        final = {**SNAPSHOT, "generated_at": "2026-12-30T10:00:00+00:00"}
        self.write(self.stub / "rows/final.json", final)
        pack, output = self.live()
        document = json.loads((pack / "data/rework.json").read_text())
        self.assertEqual(document["state"], "not_calculated")
        self.assertEqual({name: document[name] for name in final}, final)
        self.assertIn("NOT CALCULATED", output)
        self.assertIn("NOT CALCULATED", self.checked())

    def test_rwr14_a_pack_without_a_register_does_not_pass_its_check(self) -> None:
        pack, _ = self.build()
        self.checked()
        (pack / "data/rework.json").unlink()
        done = subprocess.run(["node", "docs/design/scripts/check-data.cjs"], cwd=self.root,
                              capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 1)
        self.assertIn("rework.json is absent", done.stdout + done.stderr)

    def test_rwr12_every_image_is_built_through_the_tested_command(self) -> None:
        for name, count in (("ci-public.yml", 1), ("release.yml", 2)):
            text = (ROOT / ".github/workflows" / name).read_text()
            self.assertGreaterEqual(text.count("bash scripts/ci/build-design-pack.sh"), count, name)
        text = (ROOT / ".github/workflows/publish-pack.yml").read_text()
        self.assertIn("bash scripts/ci/design-pack.sh --build", text)

    def test_rwr12_working_rules_give_the_build_a_register(self) -> None:
        pack, output = self.build()
        READER.validate(json.loads((pack / "data/rework.json").read_text()), SNAPSHOT, "build")
        self.assertNotIn("NOT CALCULATED", output)

    def test_rwr12_working_rules_replace_any_register_on_every_path(self) -> None:
        """The control: without a failure each path ships the real register, also after one."""
        not_calculated = BROKEN["not calculated"][0]
        for step in ("build", "publication", "bundle", "live"):
            for installed, document in (
                ("missing", None), ("foreign", register(git_sha="b" * 40)),
                ("not calculated", not_calculated),
            ):
                with self.subTest(f"{step}, {installed}"):
                    self.setUp()
                    self.install(document)
                    pack, output = getattr(self, step)()
                    shipped = json.loads((pack / "data/rework.json").read_text())
                    READER.validate(shipped, SNAPSHOT, step)
                    self.assertGreater(len(shipped["packages"]), 0)
                    self.assertNotIn("NOT CALCULATED", output)
                    if step != "bundle":
                        self.assertNotIn("NOT CALCULATED", self.checked())

    def never_ends(self) -> None:
        self.append("scripts/conformance_rules.py",
                    "\n\ndef build_register(*_):\n    import time\n    time.sleep(30)\n")
        self.extra = {"REWORK_REGISTER_SECONDS": "3"}

    def test_rwr12_a_rule_that_never_ends_is_stopped(self) -> None:
        self.never_ends()
        pack, output = self.build()
        self.shown(pack, output, "did not finish")

    def test_rwr13_a_rule_that_never_ends_stops_no_publication(self) -> None:
        """Also in the publisher, which runs the rules for the gap report of a new bundle."""
        pack, _ = self.build()
        before = (pack / "data/rework.json").read_bytes()
        report = self.root / "docs/evidence/conformance-gap-register.json"
        report.unlink()
        self.never_ends()
        self.extra["PACK_KEEP_REGISTER"] = "1"
        started = time.monotonic()
        self.publication()
        self.assertLess(time.monotonic() - started, 25, "the rule ran to its end")
        self.assertEqual((pack / "data/rework.json").read_bytes(), before)
        gaps = json.loads(report.read_text())
        self.assertEqual(gaps["state"], "not_calculated")
        self.assertIn("did not finish", gaps["reason"])
        with mock.patch.dict(os.environ, REWORK_REGISTER_SECONDS="3"):
            shipped, output = self.bundle()
        self.shown(shipped, output, "did not finish")

    def test_rwr14_a_reason_with_a_private_value_is_masked(self) -> None:
        self.finding(id="someone" + "@example.org", problem="")
        pack, output = self.build()
        self.shown(pack, output, "***@redacted")
        self.assertNotIn("someone" + "@", (pack / "data/rework.json").read_text() + output)

    def test_rwr14_a_package_check_is_never_cleared_by_a_failure(self) -> None:
        self.finding(problem="")
        done = subprocess.run(  # not run_in_root: this one has to refuse
            [sys.executable, "scripts/derive_rework_register.py", "--check", "wsjf_inputs:RED"],
            cwd=self.root, capture_output=True, text=True, check=False,
        )
        self.assertNotEqual(done.returncode, 0)
        self.assertNotIn("is cleared", done.stdout)


class ClosingRules(Fixture):
    def test_rwr14_an_accepted_package_still_blocks_closing(self) -> None:
        """Accepting is not resolving (the closing rules of #4725)."""
        for status in ("open", "waived", "accepted", "suppressed", "deferred"):
            row = {**package("mandatory_artefacts:RED", "RED"), "status": status}
            self.write(self.data / "rework.json", register(packages=[row]))
            self.assertFalse(self.judge("check_rework_resolution", "RED")[0], status)


class OtherReaders(Fixture):
    """Everything else that reads the register or its gap report."""

    REASON = "the finding x waiver expired"

    def setUp(self) -> None:
        super().setUp()
        self.gaps = self.base / "gaps.json"
        document = READER.not_calculated(self.data, self.REASON)
        self.write(self.gaps, READER.gaps_not_calculated(document))
        self.write(self.data / "rework.json", document)

    def record(self) -> tuple[dict, str, str, str]:
        """`publish-record.py`, as the record worker runs it: the gap report is all it knows."""
        root = self.base / "repository"
        if not root.exists():
            inputs = load("derive_rework_register", SCRIPTS / "derive_rework_register.py")
            copy_repository(root, inputs.REPOSITORY_INPUTS)
        report = root / "docs/evidence/conformance-gap-register.json"
        report.unlink(missing_ok=True)
        if self.gaps.is_file():
            shutil.copy2(self.gaps, report)
        out, pages = self.base / "record", self.base / "pages"
        done = subprocess.run(
            [sys.executable, "scripts/publish-record.py", "--snapshot", str(self.data),
             "--outputs-dir", str(self.base / "docs"), "--out", str(out), "--html-out", str(pages)],
            cwd=root, capture_output=True, text=True, check=False,
            env={**os.environ, "GITHUB_SHA": "0" * 40},
        )
        self.assertEqual(done.returncode, 0, done.stderr)
        document = json.loads((out / "standards.json").read_text())
        artefact = document["artefacts"][0]["id"]
        return (document, (pages / "index.html").read_text(),
                (pages / f"{artefact}.html").read_text(), done.stderr)

    def test_rwr14_the_served_record_shows_it(self) -> None:
        for label, report, reason in (
            ("not calculated", self.gaps.read_text(), self.REASON),
            ("unreadable", "{", "the gap report is unreadable"),
            ("without a list", {}, "the gap report has no list of gaps"),
            ("missing", None, "the gap report is missing"),
        ):
            with self.subTest(label):
                self.gaps.unlink(missing_ok=True)
                if report is not None:
                    self.write(self.gaps, report)
                document, index, page, log = self.record()
                self.assertEqual(document["rework_register"],
                                 {"state": "not_calculated", "reason": reason})
                for text in (index, page):
                    self.assertIn("Rework register: not calculated", text)
                    self.assertIn(reason, text)
                self.assertIn(f"NOT CALCULATED: {reason}", log)
        self.write(self.gaps, {"gaps": []})
        document, index, page, log = self.record()
        self.assertNotIn("rework_register", document)
        self.assertNotIn("not calculated", (index + page + log).lower())

    def test_rwr14_the_choice_documents_show_it(self) -> None:
        documents = load("publish_choice_documents_rwr", SCRIPTS / "publish-choice-documents.py")
        self.write(self.data / "msp.json", {
            "tranches": [{"id": "t0", "number": 0}], "tranche_reconciliation": [{"number": 0}]})
        programme = json.loads((self.data / "programme.json").read_text())
        programme["projects"].append({"id": "p0", "key": "P0", "name": "P", "meta": {}})
        self.write(self.data / "programme.json", programme)

        def summary() -> str:
            plans = documents.build_plans(documents.load_snapshot(self.data, self.gaps))
            return next(p["body"] for p in plans if p["category"] == "tranche-summary")

        self.assertIn(f"The audit findings are not calculated: {self.REASON}", summary())
        self.assertNotIn("No exception is recorded", summary())
        self.write(self.gaps, {"gaps": []})
        self.assertIn("No exception is recorded", summary())

    def test_rwr14_the_choice_analysis_refuses_it(self) -> None:
        analysis = load("build_choice_analysis_rwr", SCRIPTS / "build-choice-analysis.py")
        with self.assertRaisesRegex(analysis.SeedError, f"not calculated: {self.REASON}"):
            analysis.load_inputs(self.data, self.gaps, None, self.gaps)
        self.write(self.gaps, {"gaps": [FINDING]})
        self.assertEqual(analysis.read_gaps(self.gaps), [FINDING])

    def test_rwr14_the_tranche_review_evidence_refuses_it(self) -> None:
        self.write(self.data / "msp.json", {
            "programme_baselines": [
                {"id": "b", "programme_id": "p-id", "kind": "boundary", "approved_by": "x"}],
            "benefit_profiles": [{"id": "f", "programme_id": "p-id"}],
            "register_items": [{"id": "r", "kind": "risk", "project_id": "red-id"}],
        })
        programme = json.loads((self.data / "programme.json").read_text())
        self.write(self.data / "programme.json", {**programme, "programme": programme["programme"][0]})
        command = [
            sys.executable, "docs/evidence/tranche-review/inputs/tranche-12/evidence.py",
            str(self.data), "--members", "RED", "--audit", str(self.gaps),
        ]
        done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stdout), (2, ""))
        self.assertIn(f"not calculated: {self.REASON}", done.stderr)
        self.write(self.gaps, {"gaps": [], "snapshot": SNAPSHOT})
        done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_rwr14_the_safe_tranche_checks_refuse_it(self) -> None:
        text = (SCRIPTS / "ci/tests/safet_tranches_15_17.sh").read_text(encoding="utf-8")
        source = text[text.index("def load_rework()"):]
        shipped = json.loads((self.data / "rework.json").read_text())

        def require(condition: object, message: str) -> None:
            if not condition:
                raise AssertionError(message)

        scope = {"require": require, "load_json": lambda _: shipped}
        exec(source[:source.index("\n\n\n")], scope)
        with self.assertRaisesRegex(AssertionError, f"not calculated: {self.REASON}"):
            scope["load_rework"]()
        shipped = register()
        self.assertEqual(scope["load_rework"](), shipped)


class RepositoryLedgers(unittest.TestCase):
    def test_rwr12_a_repository_ledger_turns_no_pull_request_red(self) -> None:
        """This suite is a required check: it must pass whatever the repository's ledgers say."""
        holder = tempfile.TemporaryDirectory(prefix="rwr-ledgers-")
        self.addCleanup(holder.cleanup)
        root = Path(holder.name).resolve() / "repository"
        inputs = load("derive_rework_register", SCRIPTS / "derive_rework_register.py").REPOSITORY_INPUTS
        copy_repository(root, inputs)
        name = "docs/evidence/v1-conformance-findings.json"
        ledger = json.loads((root / name).read_text())
        ledger["findings"].append({**FINDING, "waiver": WAIVER})
        (root / name).write_text(json.dumps(ledger))
        (root / "docs/evidence/rework-apply.json").write_text("{")
        done = subprocess.run(
            [sys.executable, "scripts/ci/tests/test_rework_register.py", "Producer",
             "ReportOnly.test_rwr12_working_rules_give_the_build_a_register"],
            cwd=root, capture_output=True, text=True, check=False,
        )
        self.assertEqual(done.returncode, 0, done.stderr[-3000:])


class Baseline(unittest.TestCase):
    """The checks of the archived audit's strict mode, which had not come back."""

    HEADER = {
        "version": 1, "accepted_at": "x", "accepted_by": "x", "approver": "x",
        "acceptance_ref": "x", "delegation_ref": "x",
        "snapshot": {"git_sha": "x", "generated_at": "x", "manifest_sha256": "x", "outputs": 1},
    }
    ENTRY = {"rule": "r", "subject": "s", "severity": "P1", "owner": "o",
             "disposition": "rework", "expires": "2999-01-01"}
    GAP = {"rule": "r", "subject": "s", "severity": "P1", "detail": "d"}

    def report(self, entry: dict, *gaps: dict, header: dict | None = None) -> dict:
        rules = load("conformance_rules", SCRIPTS / "conformance_rules.py")
        return rules.baseline_report(
            list(gaps), {**(self.HEADER if header is None else header), "entries": [entry]}
        )

    def test_rwr15_each_baseline_check_reports_and_stops_nothing(self) -> None:
        clean = self.report(self.ENTRY, self.GAP)
        self.assertEqual((clean["findings"], clean["closed"]), ([], []))
        for label, found, needle in (
            ("header", self.report(self.ENTRY, self.GAP, header={}), "header is missing approver"),
            ("snapshot", self.report(self.ENTRY, self.GAP, header={}), "snapshot is missing git_sha"),
            ("owner", self.report({**self.ENTRY, "owner": " "}, self.GAP), "no owner: r s"),
            ("disposition", self.report({**self.ENTRY, "disposition": "x"}, self.GAP),
             "no valid disposition: r s"),
            ("expired", self.report({**self.ENTRY, "expires": "2020-01-01"}, self.GAP),
             "baseline expired: r s"),
            ("new", self.report(self.ENTRY, self.GAP, {**self.GAP, "subject": "t"}), "new P1: r t"),
            ("worse", self.report(self.ENTRY, {**self.GAP, "severity": "P0"}), "worsened to P0: r s"),
        ):
            with self.subTest(label):
                self.assertTrue(any(needle in text for text in found["findings"]), found)
        self.assertEqual(self.report(self.ENTRY)["closed"], ["r s"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
