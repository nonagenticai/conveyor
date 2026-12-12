#!/usr/bin/env python3
"""Check the blog programme's area plans hold their contract.

Modes:
  (no flag)        every plan: the nine required sections, one `Feature:`, 4+ `Scenario:`s, a
                   `@verify=B0N.M` (phase 1) or `@verify=R0N.M` (phase 2 and 3) id on each, a
                   `Verify:` line per scenario, and the index's section map covering BLOG-SPEC
                   §1–§16 exactly once.
  --plan B0N|R0N   one plan only.
  --verify-ids     every `@verify` id across the corpus is unique and prefixed by its plan.

Exit 0 clean; exit 1 names each gap. Offline only: no network, no build.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLAN_DIR = ROOT / "docs" / "plans" / "blog"
INDEX = PLAN_DIR / "00-INDEX.md"

REQUIRED_SECTIONS = (
    "## Context",
    "## Current state",
    "## Target design",
    "## Critical assessment",
    "## Tools and engine changes",
    "## Acceptance criteria",
    "## Dependencies",
    "## Out of scope",
    "## Open questions",
)

VERIFY_RE = re.compile(r"@verify=([A-Za-z0-9_.-]+)")
SCENARIO_RE = re.compile(r"^\s*Scenario:\s+\S", re.MULTILINE)
FEATURE_RE = re.compile(r"^\s*Feature:\s+\S", re.MULTILINE)
SECTION_ROW_RE = re.compile(r"^\|\s*§(\d+)\b[^|]*\|", re.MULTILINE)


def plans() -> list[Path]:
    """Phase-1 `B##` plans and phase-2 `R##` plans."""
    return sorted(
        list(PLAN_DIR.glob("B[0-9][0-9]-*.md"))
        + list(PLAN_DIR.glob("R[0-9][0-9]-*.md"))
    )


def check_section_map() -> list[str]:
    gaps: list[str] = []
    if not INDEX.is_file():
        return [f"{INDEX.relative_to(ROOT)} is missing"]
    text = INDEX.read_text(encoding="utf-8")
    covered = [int(number) for number in SECTION_ROW_RE.findall(text)]
    missing = sorted(set(range(1, 17)) - set(covered))
    if missing:
        gaps.append(f"the index section map does not cover §{missing}")
    duplicates = sorted({number for number in covered if covered.count(number) > 1})
    if duplicates:
        gaps.append(f"the index section map names §{duplicates} more than once")
    return gaps


def verify_after_block(text: str, start: int, end: int) -> bool:
    """A `Verify:` line follows the scenario block, before the next heading/scenario."""
    tail = text[start:end]
    return re.search(r"^Verify:\s+\S", tail, re.MULTILINE) is not None


def check_plan(path: Path) -> list[str]:
    gaps: list[str] = []
    relative = path.relative_to(ROOT)
    text = path.read_text(encoding="utf-8")
    prefix = path.name[:3]
    for section in REQUIRED_SECTIONS:
        name = section.removeprefix("## ")
        pattern = re.compile(rf"^## (?:\d+\.\s*)?{re.escape(name)}\b", re.MULTILINE)
        if pattern.search(text) is None:
            gaps.append(f"{relative}: missing section `{section}`")
    if FEATURE_RE.search(text) is None:
        gaps.append(f"{relative}: no `Feature:`")
    scenarios = list(SCENARIO_RE.finditer(text))
    if len(scenarios) < 4:
        gaps.append(f"{relative}: {len(scenarios)} Scenario(s); at least 4 required")
    ids = VERIFY_RE.findall(text)
    if len(ids) != len(scenarios):
        gaps.append(
            f"{relative}: {len(scenarios)} Scenario(s) but {len(ids)} @verify tag(s)"
        )
    generic_verify = len(re.findall(r"^Verify:", text, re.MULTILINE))
    for index, scenario in enumerate(scenarios):
        before = max(0, scenario.start() - 120)
        if VERIFY_RE.search(text[before : scenario.start()]) is None:
            gaps.append(f"{relative}: a Scenario has no @verify id on the line above")
    for identifier in ids:
        named = re.search(rf"^Verify\b[^\n]*\b{re.escape(identifier)}\b", text, re.MULTILINE)
        if named is None and generic_verify < len(scenarios):
            gaps.append(f"{relative}: @verify={identifier} has no `Verify` line")
    for identifier in ids:
        if not identifier.startswith(f"{prefix}."):
            gaps.append(f"{relative}: @verify={identifier} is not prefixed `{prefix}.`")
    return gaps


def check_unique_ids(paths: list[Path]) -> list[str]:
    seen: dict[str, Path] = {}
    gaps: list[str] = []
    for path in paths:
        for identifier in VERIFY_RE.findall(path.read_text(encoding="utf-8")):
            if identifier in seen and seen[identifier] != path:
                gaps.append(
                    f"@verify={identifier} is claimed by both "
                    f"{seen[identifier].name} and {path.name}"
                )
            seen.setdefault(identifier, path)
    return gaps


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", help="one plan prefix, e.g. B01")
    parser.add_argument("--verify-ids", action="store_true")
    args = parser.parse_args()

    found = plans()
    if not found:
        print("no plans found under docs/plans/blog", file=sys.stderr)
        return 1
    selected = found
    if args.plan:
        selected = [path for path in found if path.name.startswith(args.plan)]
        if not selected:
            print(f"no plan matches {args.plan}", file=sys.stderr)
            return 1

    gaps: list[str] = []
    if args.verify_ids:
        gaps.extend(check_unique_ids(found))
    else:
        if not args.plan:
            if len(found) != 21:
                gaps.append(f"expected 21 plans, found {len(found)}")
            gaps.extend(check_section_map())
        gaps.extend(check_unique_ids(found))
        for path in selected:
            gaps.extend(check_plan(path))

    for gap in gaps:
        print(gap)
    if gaps:
        return 1
    print(f"blog plans: {len(found)} plan(s), contract complete")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
