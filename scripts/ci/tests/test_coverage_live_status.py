#!/usr/bin/env python3
# @verify=T0-LIVE.1
"""Acceptance for T0-LIVE.1 — coverage follows the live programme status (#3130).

    python3 -I scripts/ci/tests/test_coverage_live_status.py [T0-LIVE.1]
"""

from __future__ import annotations

import importlib.util
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def load(name: str, relative: str):
    path = ROOT / relative
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def scenario_live1() -> None:
    module = load("build_coverage", "scripts/build-coverage.py")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "seed").mkdir(parents=True)
        (root / "docs/design/data").mkdir(parents=True)
        (root / "docs/evidence").mkdir(parents=True)
        (root / "scripts").mkdir(parents=True)
        (root / "migrations").mkdir(parents=True)
        seed_projects = [
            {
                "key": "T0", "name": "Model and contracts", "status": "closed",
                "meta": {"track": "", "plan": "docs/plans/T0.md", "issues": [], "depends_on": []},
            },
            {
                "key": "T1", "name": "Plan spine", "status": "active",
                "meta": {"track": "", "plan": "docs/plans/T1.md", "issues": [], "depends_on": []},
            },
        ]
        live_projects = [
            {
                "key": "T0", "name": "Model and contracts", "status": "active",
                "meta": {
                    "track": "", "plan": "docs/plans/T0.md", "issues": [], "depends_on": [],
                    "reopen_reason": "reopened for the retrospective rework",
                    "reopened_at": "2026-12-01T10:00:00+00:00",
                },
            },
            {
                "key": "T1", "name": "Plan spine", "status": "active",
                "meta": {"track": "", "plan": "docs/plans/T1.md", "issues": [], "depends_on": []},
            },
            {
                "key": "LIVE-ONLY", "name": "Live-only project", "status": "active",
                "meta": {},
            },
        ]
        (root / "seed/programme.json").write_text(
            json.dumps({"projects": seed_projects}), encoding="utf-8"
        )
        (root / "docs/design/data/programme.json").write_text(
            json.dumps({"projects": live_projects}), encoding="utf-8"
        )
        (root / "docs/design/data/issues.json").write_text(
            json.dumps({"issues": []}), encoding="utf-8"
        )
        (root / "docs/design/data/actions.json").write_text(
            json.dumps({"actions": []}), encoding="utf-8"
        )
        (root / "docs/evidence/claims.json").write_text(
            json.dumps({"rows": []}), encoding="utf-8"
        )
        (root / "scripts/v2-slice-artefacts.json").write_text(
            json.dumps({"slices": {"T0": {"tables": [], "actions": [], "modules": [], "status": "proposed", "evidence": ["docs/SPEC_V2.md"]}}}),
            encoding="utf-8",
        )
        (root / "docs/design/v2.js").write_text(
            "const pages = {};\nconst titles = {};\n", encoding="utf-8"
        )

        document = module.build(root)
        rows = {row["key"]: row for row in document["projects"]}
        check("T0" in rows, "the seed project T0 is missing from coverage")
        check(
            rows["T0"].get("project_status") == "active",
            f"coverage reports the frozen seed status instead of live active: {rows['T0']!r}",
        )
        check(
            rows["T0"].get("reopen_reason") == "reopened for the retrospective rework",
            f"coverage does not carry the live reopen_reason: {rows['T0']!r}",
        )
        check(
            rows["T1"].get("project_status") == "active",
            f"live active status lost for T1: {rows['T1']!r}",
        )
        check(
            "LIVE-ONLY" in rows,
            "the live-only project from the snapshot is missing from coverage",
        )
        check(
            rows["LIVE-ONLY"].get("project_status") == "active",
            f"the live-only project's live status is not reported: {rows['LIVE-ONLY']!r}",
        )
        check(
            document["summary"]["projects"]["total"] == len(document["projects"]) == 3,
            f"the summary total does not match the merged project set: {document['summary']['projects']!r}",
        )
    print("ok: T0-LIVE.1 coverage follows live project status and includes the live-only project")


SCENARIOS = {"T0-LIVE.1": scenario_live1}


def main(argv: list[str]) -> int:
    selected = argv[0] if argv else None
    if selected is not None and selected not in SCENARIOS:
        print(
            f"usage: {argv[0] if argv else 'test_coverage_live_status.py'} [{'|'.join(SCENARIOS)}]",
            file=sys.stderr,
        )
        return 2
    failures = 0
    for name, fn in SCENARIOS.items():
        if selected is not None and name != selected:
            continue
        try:
            fn()
        except AssertionError as error:
            print(f"FAIL: {name}: {error}", file=sys.stderr)
            failures += 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
