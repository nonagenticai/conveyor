#!/usr/bin/env python3
"""The declared output of each DESIGN-PUBLISH work package is published with its provenance.

@verify=DESIGN-PUBLISH-01a2c136-9811-1 — architecture-design, of 01a2c136-9811-79c7-8bbe-e33cac272b92
@verify=DESIGN-PUBLISH-01a2c136-aa5e-1 — project-brief, of 01a2c136-aa5e-768e-b93e-76c57a58aefb

Both packages promise an output "published with gate, commit and owner provenance". A page that
exists is not enough: the index and the page must name the same gate, owner, hash and version, and
the commit must be the one the snapshot was rendered from. That commit says when the pack was rendered.
It does not say who wrote the output, or when.

The two package tests judge the pinned design-pack snapshot and print which one. They do not read the
live record, and the snapshot has no approval row for the gate, so both are printed as open.
`PackageOutputRuleTests` needs no design pack: it breaks one part at a time and expects a refusal.

The other scenarios of the two packages are Rust tests that carry their own `@verify` ids.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
_SPEC = importlib.util.spec_from_file_location(
    "design_publish_audit", Path(__file__).with_name("test_audit_design_publish.py")
)
audit = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(audit)

UUID = re.compile(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}")
SHA256 = re.compile(r"[0-9a-f]{64}")
PAGE_FIELDS = ("kind", "version", "hash", "status", "owner", "gate", "commit")


def package_output_problems(
    kind: str, outputs: list[dict], pages: dict[str, str], snapshot_sha: str
) -> list[str]:
    """Why the declared output `kind` is not published with its provenance (empty = it is)."""
    entries = [o for o in outputs if (o.get("provenance") or {}).get("kind") == kind]
    if not entries:
        return [f"no published {kind}"]
    problems = audit.output_problems(entries, pages)
    for entry in entries:
        name, provenance = entry.get("id"), entry["provenance"]
        page = pages.get(str(name), "")
        if not entry.get("published_at") or provenance.get("status") != "active":
            problems.append(f"{name}: is not an active published output")
        if not UUID.fullmatch(str(provenance.get("gate"))):
            problems.append(f"{name}: gate {provenance.get('gate')!r} is no approval id")
        if not SHA256.fullmatch(str(provenance.get("hash"))):
            problems.append(f"{name}: hash {provenance.get('hash')!r} is no sha256")
        if provenance.get("commit") != snapshot_sha:
            problems.append(
                f"{name}: commit {provenance.get('commit')!r} is not the snapshot's {snapshot_sha}"
            )
        for field in PAGE_FIELDS:
            shown = re.search(rf'data-provenance-{field}="([^"]*)"', page)
            if shown is None or shown.group(1) != str(provenance.get(field)):
                problems.append(f"{name}: the page and the index disagree on {field}")
        if len(audit.visible_text(page).split()) < audit.SUBSTANTIVE_WORDS:
            problems.append(f"{name}: the page has fewer than {audit.SUBSTANTIVE_WORDS} words")
    return problems


def render(entry: dict, body: str = "real body " * 100) -> str:
    shown = " ".join(f'data-provenance-{f}="{entry["provenance"][f]}"' for f in PAGE_FIELDS)
    return f"<dl {shown}></dl><main>{body}</main>"


class PackageOutputRuleTests(unittest.TestCase):
    KIND, COMMIT = "architecture-design", "a" * 40

    def setUp(self):
        self.entry = {
            "id": "o1",
            "path": "docs/output-o1.html",
            "published_at": "2026-12-14T17:45:41Z",
            "provenance": {
                "kind": self.KIND, "version": 1, "hash": "b" * 64, "status": "active",
                "owner": "georgiedekker", "gate": "01a2759a-71ca-72fd-a05f-c5bf91b35df8",
                "commit": self.COMMIT,
            },
        }

    def problems(self, entry: dict, page: str | None = None) -> list[str]:
        pages = {"o1": render(entry) if page is None else page}
        return package_output_problems(self.KIND, [entry], pages, self.COMMIT)

    def test_a_complete_output_is_accepted(self):
        self.assertEqual(self.problems(self.entry), [])

    def test_each_missing_or_false_part_is_refused(self):
        # The page is rendered from the broken entry, so page and index agree on the defect.
        for field, value in (
            ("gate", ""), ("gate", "unrecorded"), ("commit", ""), ("commit", "c" * 40),
            ("owner", ""), ("owner", "conveyor-e2e"), ("hash", "none"), ("status", "superseded"),
        ):
            with self.subTest(field=field, value=value):
                bad = copy.deepcopy(self.entry)
                bad["provenance"][field] = value
                self.assertTrue(self.problems(bad))
        self.assertTrue(self.problems({**self.entry, "published_at": None}))

    def test_the_page_must_exist_be_written_and_agree_with_the_index(self):
        self.assertTrue(self.problems(self.entry, ""))
        self.assertTrue(self.problems(self.entry, render(self.entry, "stub")))
        self.assertTrue(self.problems(self.entry, render(self.entry) + "<p>TODO</p>"))
        for field in PAGE_FIELDS:
            with self.subTest(field):
                other = copy.deepcopy(self.entry)
                other["provenance"][field] = "other"
                self.assertEqual(len(self.problems(self.entry, render(other))), 1)

    def test_an_output_of_another_kind_does_not_count(self):
        pages = {"o1": render(self.entry)}
        self.assertEqual(
            package_output_problems("project-brief", [self.entry], pages, self.COMMIT),
            ["no published project-brief"],
        )

    def test_the_packs_own_check_refuses_an_output_without_a_gate_or_commit(self):
        """`check-outputs.cjs` is what stops a pack build, so it is run, not read."""
        def check(entry: dict) -> int:
            with tempfile.TemporaryDirectory() as tmp:
                (Path(tmp) / "docs").mkdir()
                (Path(tmp) / entry["path"]).write_text(render(entry), encoding="utf-8")
                (Path(tmp) / "docs" / "outputs.js").write_text(
                    f"window.CONVEYOR_OUTPUTS = {json.dumps({'outputs': [entry]})};\n", encoding="utf-8"
                )
                return subprocess.run(
                    ["node", str(audit.CHECK_OUTPUTS), "--require-provenance", "--pack", tmp],
                    capture_output=True,
                ).returncode

        self.assertEqual(check(self.entry), 0)
        for field in ("gate", "commit"):
            bad = copy.deepcopy(self.entry)
            bad["provenance"][field] = ""
            self.assertEqual(check(bad), 1, field)


class PackageOutputCase(audit.PackTestCase):
    def assert_published(self, scenario: str, kind: str) -> None:
        judged = audit.snapshot_name()
        manifest = json.loads((audit.PACK / "data" / "manifest.json").read_text(encoding="utf-8"))
        print(f"{scenario}: snapshot: {judged}")
        print(f"{scenario}: open: the live output and the approval behind its gate were not read")
        outputs, pages = audit.published_outputs()
        for entry in outputs:
            if (entry.get("provenance") or {}).get("kind") != kind:
                continue
            print(
                f"{scenario}: commit {entry['provenance']['commit'][:12]} is when the pack was "
                f"rendered, not who wrote the output or when"
            )
            if audit.RETROSPECTIVE.search(entry["title"]):
                print(
                    f"{scenario}: open question for George: may an output titled retrospective "
                    f"count? {entry['title']}"
                )
        self.assertEqual(
            package_output_problems(kind, outputs, pages, manifest["git_sha"]), [], judged
        )


class ArchitectureDesignTests(PackageOutputCase):
    def test_the_architecture_design_names_its_gate_owner_and_render_commit(self):
        """@verify=DESIGN-PUBLISH-01a2c136-9811-1"""
        self.assert_published("DESIGN-PUBLISH-01a2c136-9811-1", "architecture-design")


class ProjectBriefTests(PackageOutputCase):
    def test_the_project_brief_names_its_gate_owner_and_render_commit(self):
        """@verify=DESIGN-PUBLISH-01a2c136-aa5e-1"""
        self.assert_published("DESIGN-PUBLISH-01a2c136-aa5e-1", "project-brief")


if __name__ == "__main__":
    unittest.main(verbosity=2)
