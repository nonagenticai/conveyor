#!/usr/bin/env python3
"""Check that a role skill can execute the procedure it states.

A skill's `allowed-actions` is the session's contract: an action named in the Procedure or
Record but absent from that list is a capability the role cannot invoke. The measured case
(2026-11-30): `pmo-lead` states that it maintains the risk/issue register while its frontmatter
does not grant `registers.*`; a session following the skill gets a 403 and reports a blocker.

The checker also pins the architecture skills to the content the ADM gate now requires: the
Phase C data artefacts and the diagram-as-document rule. Those strings are the regression test
for #1090's skill edits.

Usage:
    python3 scripts/check-skills.py --check
    python3 scripts/check-skills.py --self-test
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SKILLS = ROOT / ".claude" / "skills"
DEFAULT_ACTIONS = ROOT / "crates" / "actions" / "src"

# A backticked dotted name is an action reference. The registry filter keeps prose and crate
# names out: only names the action sources define are checked.
ACTION_REF = re.compile(r"`([a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+)`")
# `#[crate::action(name = "…")]`; the dotted prefix excludes ordinary `name = "…"` literals.
ACTION_DEF = re.compile(r'name\s*=\s*"([a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+)"')
ALLOWED_BLOCK = re.compile(r"^allowed-actions:\s*\n((?:[ \t]+- .*\n)+)", re.M)
ALLOWED_ITEM = re.compile(r"^[ \t]+- (\S+)\s*$", re.M)

# Acts another role performs; naming them is not a capability gap.
OTHER_ROLE_ACTS: dict[str, set[str]] = {
    "programme-architect": {
        "architecture.board_decide",
        "architecture.contracts_approve",
    },
    "solution-architect": {"architecture.contracts_approve"},
    # The kata skill states it plainly: adoption is a person's decision, not the role's.
    "kata": {"kata.adopt"},
    # The three modeller skills state both rules plainly: the document is published by an
    # admin ("you never call `documents.publish`") and the artefact is approved by a distinct
    # approver ("never yours"). Naming the act is the refusal, not a grant.
    "archimate-modeller": {"architecture.artifacts_approve", "documents.publish"},
    "bpmn-modeller": {"architecture.artifacts_approve", "documents.publish"},
    "uml-modeller": {"architecture.artifacts_approve", "documents.publish"},
}

# Actions named as somebody else's act in every skill's verify note, or as a runner rather than
# a role grant. They are not evidence about this role's capability.
IGNORED_ACTIONS = {
    "channels.policy_set",  # the operator's one grant call
    "media.run_gherkin",    # the browser executor, not a role action
}

# Known, tracked gaps. Each entry must name the unit that closes it; a gap without a removal
# plan is not a baseline, it is a hole. Empty since #1157 closed pmo-lead's register gap.
KNOWN_GAPS: dict[str, dict[str, str]] = {}

# The architecture skills must name the artefacts the ADM gate now refuses to pass without.
CONTENT_RULES: dict[str, tuple[str, ...]] = {
    # The blocker register (#1157): the PMO names every register action it uses, and the three
    # delivery skills carry the owned-row protocol (a blocker becomes an owned, dated register
    # row or coach card; one bounded check of at most 10 min; no watch loops).
    "pmo-lead": (
        "registers.create",
        "registers.update",
        "registers.get",
        "registers.list",
        "review_at",
    ),
    "issue-deliver": (
        "register",
        "review_at",
        "10 min",
    ),
    "issue-sweep": (
        "register",
        "review_at",
    ),
    "kanban-coach": (
        "register",
        "review_at",
        "10 min",
    ),
    "programme-architect": (
        "TOGAF",
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        ".mmd",
        "light/dark SVG",
        "meta.viewpoint",
        "document_id",
    ),
    "solution-architect": (
        "TOGAF",
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        ".mmd",
        "light/dark SVG",
        "meta.viewpoint",
        "document_id",
    ),
    "standards-author": (
        "TOGAF",
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        ".mmd",
        "light/dark SVG",
        "meta.viewpoint",
        "document_id",
    ),
    # The delivery skill must send a session through the diff gate and, after a red run, through
    # the exact failing test locally. This is the process failure that let #1090 push twice.
    "issue-deliver": ("gate-affected.sh", "exact failing test"),
}


def load_registry(actions_src: Path) -> set[str]:
    """Every action name a `#[crate::action(name = "…")]` declares under the actions src."""
    found: set[str] = set()
    for path in sorted(actions_src.rglob("*.rs")):
        found.update(ACTION_DEF.findall(path.read_text(encoding="utf-8")))
    return found


def allowed_actions(text: str) -> set[str]:
    block = ALLOWED_BLOCK.search(text)
    return set(ALLOWED_ITEM.findall(block.group(1))) if block else set()


def check_skills(
    skills_dir: Path,
    registry: set[str],
    *,
    content_rules: dict[str, tuple[str, ...]] | None = None,
    other_role_acts: dict[str, set[str]] | None = None,
    known_gaps: dict[str, dict[str, str]] | None = None,
) -> tuple[list[str], list[str]]:
    """Return (failures, warnings) for every skill under `skills_dir`."""
    content_rules = CONTENT_RULES if content_rules is None else content_rules
    other_role_acts = OTHER_ROLE_ACTS if other_role_acts is None else other_role_acts
    known_gaps = KNOWN_GAPS if known_gaps is None else known_gaps
    failures: list[str] = []
    warnings: list[str] = []

    for path in sorted(skills_dir.glob("*/SKILL.md")):
        name = path.parent.name
        text = path.read_text(encoding="utf-8")
        allowed = allowed_actions(text)

        unknown_allowed = sorted(allowed - registry)
        if unknown_allowed:
            failures.append(
                f"{name}: allowed-actions names unknown action(s): {', '.join(unknown_allowed)}"
            )

        named = sorted(set(ACTION_REF.findall(text)) & registry)
        exceptions = other_role_acts.get(name, set())
        for action in named:
            if action in IGNORED_ACTIONS:
                continue
            if action in allowed or action in exceptions:
                continue
            gap = known_gaps.get(name, {}).get(action)
            if gap:
                warnings.append(f"{name}: {action} is a known gap until {gap}")
                continue
            failures.append(
                f"{name}: names `{action}` in its procedure but does not allow it"
            )

        for required in content_rules.get(name, ()):
            if required not in text:
                failures.append(f"{name}: the required content {required!r} is missing")

    return failures, warnings


def self_test() -> int:
    """Fixtures for the gap, the allowed gap, the unknown action and the other-role act."""
    registry = {"architecture.artifacts_create", "registers.create", "architecture.board_decide"}
    passed = 0

    def fixture(skill: str, allowed: str, body: str) -> Path:
        # A fresh root per fixture: `check_skills` scans every `*/SKILL.md` under its root, so a
        # shared root would carry one fixture's failure into the next assertion.
        root = Path(tempfile.mkdtemp(dir=tmp))
        skill_dir = root / skill
        skill_dir.mkdir(parents=True, exist_ok=True)
        (skill_dir / "SKILL.md").write_text(
            "---\n"
            f"name: {skill}\n"
            f"allowed-actions:\n{allowed}"
            "---\n\n"
            f"## Procedure\n\n{body}\n",
            encoding="utf-8",
        )
        return root

    with tempfile.TemporaryDirectory() as tmp:
        root = fixture("tester", "", "Call `registers.create`.")
        failures, warnings = check_skills(root, registry, content_rules={})
        assert any("registers.create" in finding for finding in failures), failures
        passed += 1

        root = fixture("tester", "  - registers.create\n", "Call `registers.create`.")
        failures, _ = check_skills(root, registry, content_rules={})
        assert not failures, failures
        passed += 1

        root = fixture("tester", "  - not.real\n", "Do the work.")
        failures, _ = check_skills(root, registry, content_rules={})
        assert any("not.real" in finding for finding in failures), failures
        passed += 1

        root = fixture(
            "programme-architect", "", "The Board runs `architecture.board_decide`."
        )
        failures, _ = check_skills(root, registry, content_rules={})
        assert not failures, failures
        passed += 1

        root = fixture("tester", "", "Call `registers.create`.")
        failures, warnings = check_skills(
            root,
            registry,
            content_rules={},
            known_gaps={"tester": {"registers.create": "#1"}},
        )
        assert not failures and any("#1" in warning for warning in warnings), (
            failures,
            warnings,
        )
        passed += 1

    print(f"check-skills: self-test OK ({passed} checks)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skills-dir", type=Path, default=DEFAULT_SKILLS)
    parser.add_argument("--actions-src", type=Path, default=DEFAULT_ACTIONS)
    parser.add_argument("--check", action="store_true", help="check the repository skills")
    parser.add_argument("--self-test", action="store_true", help="run the fixture matrix")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if not args.check:
        parser.error("one of --check or --self-test is required")

    registry = load_registry(args.actions_src)
    if not registry:
        print("check-skills: no actions found; is --actions-src correct?", file=sys.stderr)
        return 1
    failures, warnings = check_skills(args.skills_dir, registry)
    for warning in warnings:
        print(f"warning: {warning}")
    for failure in failures:
        print(f"FAIL: {failure}")
    if failures:
        print(f"check-skills: {len(failures)} failure(s)", file=sys.stderr)
        return 1
    print(f"check-skills: {len(list(args.skills_dir.glob('*/SKILL.md')))} skills checked; 0 failures")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
