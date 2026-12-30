#!/usr/bin/env python3
"""project_record_rules — does one project's own record follow the rules the product enforces?

The product refuses a bad write; these rules judge the record that is there. They read a design-pack
snapshot (`programme.json`, `msp.json`, `work.json`, `architecture.json`) and change nothing.

    python3 -I scripts/ci/project_record_rules.py <rule> --project <KEY> [--snapshot <dir>]

Rules:
  contract-packages   the live delivery contract names every open or accepted work package, by id
                      or by full title (the baseline half is `scope_covers_open_packages` in
                      scripts/verify-project.py)
  phase-evidence      every ADM phase the project claims was closed by the phase gate and cites its
                      artefacts and approval, and for G and H its contract and compliance review
  delivery-items      every open or accepted work package has a story, tagged scenarios and an
                      INVEST definition of ready; an accepted one has a verified row per scenario
  benefit-baseline    the project's benefit baseline is a measurement, not an invented zero

The snapshot is $VERIFY_SNAPSHOT when set, else docs/design/data.
Exit codes: 0 the record follows the rule · 1 it does not · 2 there is nothing to judge.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FILES = ("programme", "msp", "work", "architecture")
INVEST = ("independent", "negotiable", "valuable", "estimable", "small", "testable")
REVIEWED_PHASES = {"g", "h"}


class Unjudgeable(ValueError):
    """The record lacks what the rule needs, so it can neither pass nor fail."""


def rows(record: dict, document: str, table: str) -> list[dict]:
    value = record.get(document, {}).get(table)
    if not isinstance(value, list):
        raise Unjudgeable(f"{document}.json carries no `{table}` list")
    return [row for row in value if isinstance(row, dict)]


def project_id(record: dict, key: str) -> str:
    for project in rows(record, "programme", "projects"):
        if project.get("key") == key and project.get("id"):
            return str(project["id"])
    raise Unjudgeable(f"the record has no project {key}")


def packages(record: dict, key: str) -> list[dict]:
    owner = project_id(record, key)
    found = [
        node
        for node in rows(record, "msp", "wbs_nodes")
        if node.get("project_id") == owner
        and node.get("kind") == "work_package"
        and node.get("status") != "cancelled"
    ]
    if not found:
        raise Unjudgeable(f"{key} has no open or accepted work package")
    return found


def label(node: dict) -> str:
    return f"{node.get('id')} ({node.get('title') or 'untitled'})"


def words(value: object) -> str:
    """Every string inside a JSON value, one per line, with its white space made regular."""
    if isinstance(value, dict):
        return "\n".join(words(item) for item in value.values())
    if isinstance(value, list):
        return "\n".join(words(item) for item in value)
    return " ".join(value.split()) if isinstance(value, str) else ""


def contract_packages(record: dict, key: str) -> list[str]:
    owner = project_id(record, key)
    live = [
        contract
        for contract in rows(record, "architecture", "contracts")
        if contract.get("project_id") == owner
        and contract.get("kind") == "delivery_contract"
        and contract.get("status") == "live"
    ]
    named = packages(record, key)
    if not live:
        return [f"{key} has no live delivery contract"]
    text = "\n".join(words([contract.get("title"), contract.get("body")]) for contract in live)
    return [
        f"the live delivery contract does not name {label(node)}"
        for node in named
        if str(node.get("id")) not in text
        and " ".join(str(node.get("title") or "\0").split()) not in text
    ]


def phase_code(node: dict) -> str:
    """The ADM phase of a WBS phase node; '' for a phase node that is not an ADM phase."""
    title = str(node.get("title") or "").strip().lower()
    return title.removeprefix("phase ") if title.startswith("phase ") else ""


def phase_evidence(record: dict, key: str) -> list[str]:
    owner = project_id(record, key)
    approved: dict[str, set[str]] = {}
    for artefact in rows(record, "architecture", "artifacts"):
        if artefact.get("project_id") == owner and artefact.get("status") == "approved":
            approved.setdefault(str(artefact.get("phase_code")), set()).add(str(artefact["id"]))
    nodes = {
        phase_code(node): node
        for node in rows(record, "msp", "wbs_nodes")
        if node.get("project_id") == owner
        and node.get("kind") == "phase"
        and node.get("status") != "cancelled"
        and phase_code(node)
    }
    # A project claims a phase by approving an artefact for it, or by marking the phase accepted.
    claimed = set(approved) | {c for c, node in nodes.items() if node.get("status") == "accepted"}
    if not claimed:
        raise Unjudgeable(f"{key} claims no ADM phase")
    problems = []
    for code in sorted(claimed):
        node = nodes.get(code)
        if node is None:
            problems.append(f"phase {code} has approved artefacts and no phase node")
            continue
        if node.get("status") != "accepted":
            problems.append(f"phase {code} has approved artefacts and is still {node['status']}")
            continue
        # The shape architecture.phases_advance writes; a hand-made acceptance has another one.
        evidence = node.get("evidence") if isinstance(node.get("evidence"), dict) else {}
        cited = {str(artefact) for artefact in evidence.get("artifacts") or []}
        if not cited:
            problems.append(f"phase {code} is accepted and cites no artefact")
        for unknown in sorted(cited - approved.get(code, set())):
            problems.append(f"phase {code} cites {unknown}, which is not its approved artefact")
        needed = ["approval"]
        if code in REVIEWED_PHASES:
            needed += ["contract", "compliance_review"]
        problems += [
            f"phase {code} is accepted and cites no {name}"
            for name in needed
            if not evidence.get(name)
        ]
    return problems


def delivery_items(record: dict, key: str) -> list[str]:
    cards = {str(card.get("id")): card for card in rows(record, "work", "cards")}
    problems = []
    for node in packages(record, key):
        name = label(node)
        # The snapshot publishes a spec only when the product's own validator accepts it.
        spec = (cards.get(str(node.get("card_id"))) or {}).get("spec")
        if not isinstance(spec, dict):
            problems.append(f"{name} has no valid spec")
            continue
        story = spec.get("story") or {}
        if not all(str(story.get(part) or "").strip() for part in ("persona", "action", "benefit")):
            problems.append(f"{name} has an incomplete story")
        scenarios = [row for row in spec.get("scenarios") or [] if isinstance(row, dict)]
        if not scenarios:
            problems.append(f"{name} has no scenario")
        if any(not row.get("verify") for row in scenarios):
            problems.append(f"{name} has a scenario without a @verify id")
        dor = spec.get("dor") or {}
        unmet = [c for c in INVEST if (dor.get(c) or {}).get("met") is not True]
        if unmet:
            problems.append(f"{name} is not ready: " + ", ".join(unmet))
        if node.get("status") == "accepted":
            verified = {
                row.get("scenario")
                for row in spec.get("dod") or []
                if isinstance(row, dict) and row.get("verified") is True and row.get("evidence")
            }
            problems += [
                f"{name} is accepted and scenario {row.get('key')} is not verified"
                for row in scenarios
                if row.get("key") not in verified
            ]
    return problems


def benefit_baseline(record: dict, key: str) -> list[str]:
    owner = project_id(record, key)
    profiles = [p for p in rows(record, "msp", "benefit_profiles") if p.get("project_id") == owner]
    if not profiles:
        return [f"{key} has no benefit profile"]
    problems = []
    for profile in profiles:
        name = f"benefit {profile.get('id')}"
        baseline = profile.get("baseline")
        if not isinstance(baseline, dict):
            problems.append(f"{name} has no structured baseline")
            continue
        value = baseline.get("value")
        if isinstance(value, bool) or not isinstance(value, int | float):
            problems.append(f"{name} has no numeric baseline value")
            continue
        missing = [f for f in ("unit", "measured_at", "method") if not baseline.get(f)]
        if missing:
            problems.append(f"{name} baseline lacks " + ", ".join(missing))
        # A zero is a fine measurement when an instrument read it, and an invention otherwise.
        evidence = baseline.get("evidence")
        if not isinstance(evidence, dict) or not evidence.get("instrument"):
            problems.append(f"{name} baseline {value:g} names no instrument that read it")
        elif evidence.get("value") != value:
            problems.append(f"{name} baseline {value:g} is not the value its evidence recorded")
    return problems


RULES = {
    "contract-packages": contract_packages,
    "phase-evidence": phase_evidence,
    "delivery-items": delivery_items,
    "benefit-baseline": benefit_baseline,
}


def load(directory: Path) -> dict:
    try:
        return {
            name: json.loads((directory / f"{name}.json").read_text(encoding="utf-8"))
            for name in FILES
        }
    except (OSError, json.JSONDecodeError) as error:
        raise Unjudgeable(f"the snapshot cannot be read: {error}") from None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("rule", choices=RULES)
    parser.add_argument("--project", required=True)
    default = os.environ.get("VERIFY_SNAPSHOT") or ROOT / "docs" / "design" / "data"
    parser.add_argument("--snapshot", type=Path, default=Path(default))
    args = parser.parse_args(argv)
    try:
        problems = RULES[args.rule](load(args.snapshot), args.project)
    except Unjudgeable as error:
        print(f"{args.rule}: {error}", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"{args.rule}: {problem}", file=sys.stderr)
    if not problems:
        print(f"{args.rule}: {args.project} follows the rule")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
